//! Proves stop handling and store-before-ACK on the real chunk-journaled hosts.
use super::super::{
    Flow, Protocol as _, Session,
    protocol::{feed, journal_and_feed},
};
use super::synthetic;
use crate::intake;
use crate::machine::{poct, protocols::StreamSession};
use analyte_fixtures::poct as peer;
use analyte_store::{Handle, OperatorError, Reading};
use std::time::Duration;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::sync::watch;

// LIS01-A2 §§6.5.2.3 and 6.5.2.5, Biolyte V4.2A Appendix VI §2.2,
// and ADR 0034. The second read completes a split frame.
#[tokio::test]
async fn record_only_astm_refuses_a_stalled_frame_journal_within_the_original_window()
-> Result<(), crate::Error> {
    use analyte_framing::astm::{ACK, ENQ, FrameNumber, Limit, NAK, encode};
    use std::time::Instant;

    let temp = tempfile::tempdir()?;
    let path = analyte_fixtures::write_machine(
        temp.path(),
        &analyte_fixtures::astm_tcp(),
        "127.0.0.1:5600",
    )?;
    std::fs::write(
        temp.path().join("site.toml"),
        "schema_version = 1\nendpoint = '127.0.0.1:5600'\nretention = 'keep'\n[recording]\n",
    )?;
    let program = crate::installation::config::Program::load(&path)?;
    let mut store =
        crate::runtime::service::open_store(&program, Box::new(analyte_fixtures::UnlimitedSpace))
            .await?;
    let machine = program.machines().first().ok_or("synthetic machine")?;
    let analyte_config::Stack::Record(settings) = machine.snapshot.effective().stack() else {
        return Err("record settings".into());
    };
    let analyte_config::recording::RecordLink::Astm(link) = settings.link() else {
        return Err("ASTM profile".into());
    };
    let evidence = intake::ConnectionEvidence::new(machine)?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let mut peer = tokio::net::TcpStream::connect(listener.local_addr()?).await?;
    let (stream, _) = listener.accept().await?;
    let (mut conn, side) =
        analyte_transport::connection(analyte_transport::Limits::new(4, Duration::from_secs(30))?);
    let cancel = conn.cancellation();
    let (_signal, stop) = watch::channel(false);
    let exchange = async {
        conn.receive().await?;
        let mut host = crate::machine::astm::recording::Host::open(machine, link, settings)?;
        let mut session = Session::new(&evidence, settings.as_ref(), &store, &mut conn, stop);
        journal_and_feed(&mut host, &mut session, Instant::now(), vec![ENQ]).await?;
        assert_eq!(peer.read_u8().await?, ACK);
        let frame = encode(b"R|synthetic\r", FrameNumber::FIRST, Limit::default())?
            .next()
            .ok_or("frame")?;
        let (&last, prefix) = frame.split_last().ok_or("empty frame")?;
        journal_and_feed(&mut host, &mut session, Instant::now(), prefix.to_vec()).await?;

        let (started, ready) = tokio::sync::oneshot::channel();
        let (release, blocked) = std::sync::mpsc::channel();
        let stall = store.request::<_, analyte_store::WorkerError>(crate::deadline()?, move |_| {
            let _ = started.send(());
            let _ = blocked.recv_timeout(Duration::from_secs(5));
            Ok(())
        });
        let refuse = async {
            ready.await?;
            tokio::time::pause();
            let received = tokio::time::Instant::now()
                .checked_sub(Duration::from_millis(12_990))
                .ok_or("arrival time")?;
            let (outcome, ()) = tokio::join!(biased;
                journal_and_feed(&mut host, &mut session, received.into_std(), vec![last]),
                tokio::time::advance(Duration::from_millis(10)),
            );
            let elapsed = received.elapsed();
            tokio::time::resume();
            release.send(())?;
            let error = outcome
                .err()
                .ok_or("journal timeout must end the session")?;
            assert!(error.to_string().contains("storage"), "{error}");
            assert!(elapsed < Duration::from_secs(15), "{elapsed:?}");
            assert_eq!(peer.read_u8().await?, NAK);
            Ok::<_, crate::Error>(())
        };
        let (stalled, refused) = tokio::join!(stall, refuse);
        stalled?;
        refused
    };
    let session = async {
        let result = exchange.await;
        cancel.cancel();
        result
    };
    let (result, pumped) = tokio::time::timeout(analyte_fixtures::HANG_GUARD, async {
        tokio::join!(session, analyte_transport::tcp::pump(stream, side))
    })
    .await?;
    result?;
    pumped?;
    store.shutdown(crate::deadline()?).await?;
    Ok(())
}

/// Every receipt in the store: its raw bytes and, when parked, its reason.
async fn journal(store: &Handle) -> Result<Vec<(Vec<u8>, Option<String>)>, crate::Error> {
    Ok(store
        .request::<_, OperatorError>(crate::deadline()?, |s| {
            let mut receipts = Vec::new();
            for metadata in s.receipts("")? {
                let raw = s
                    .receipt(metadata.id)?
                    .ok_or(OperatorError::Corruption)?
                    .raw;
                let reason = match s.interpretation(metadata.id, 1)?.map(|e| e.outcome) {
                    Some(Reading::Failed(reason)) => Some(reason.as_str().to_owned()),
                    Some(Reading::Results(_)) | None => None,
                };
                receipts.push((raw, reason));
            }
            Ok(receipts)
        })
        .await?)
}

/// Risk 1 of the one-runner step: a chunk that reached the host before a stop
/// is journaled once before the dialog sees it (so before its ACK), and the stop
/// then reaches the dialog as a disconnect that parks the open transfer.
/// Source: AGENTS.md safety rules 1 and 2; ADR 0003; VIDAS Literal ENQ/ACK.
// ADR 0003
#[tokio::test(flavor = "current_thread")]
async fn vidas_chunk_before_stop_is_journaled_then_parked() -> Result<(), crate::Error> {
    let temp = tempfile::tempdir()?;
    let (program, mut store) = synthetic(
        temp.path(),
        include_str!("../../../../../core/config/examples/vidas_literal.toml"),
    )
    .await?;
    let machine = program.machines().first().ok_or("synthetic machine")?;
    let analyte_config::Stack::Vidas(settings) = machine.snapshot.effective().stack() else {
        return Err("VIDAS settings".into());
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let mut peer = tokio::net::TcpStream::connect(listener.local_addr()?).await?;
    let (stream, _) = listener.accept().await?;
    let (mut conn, side) =
        analyte_transport::connection(analyte_transport::Limits::new(4, Duration::from_secs(5))?);
    let cancel = conn.cancellation();
    let (signal, stop) = watch::channel(false);
    let session = async {
        let result = crate::machine::protocols::session(
            machine,
            StreamSession::Vidas(settings),
            &store,
            &mut conn,
            stop,
        )
        .await;
        cancel.cancel();
        result
    };
    let machine_side = async {
        peer.write_all(&[5]).await?;
        let mut ack = [0u8; 1];
        peer.read_exact(&mut ack).await?;
        signal.send(true)?;
        let mut rest = Vec::new();
        peer.read_to_end(&mut rest).await?;
        Ok::<_, crate::Error>((ack, rest))
    };
    let (result, pumped, replies) = tokio::time::timeout(analyte_fixtures::HANG_GUARD, async {
        tokio::join!(
            session,
            analyte_transport::tcp::pump(stream, side),
            machine_side
        )
    })
    .await?;
    pumped?;
    let (ack, rest) = replies?;
    assert_eq!(ack, [6], "ENQ is acknowledged");
    assert!(rest.is_empty(), "nothing is sent after the stop: {rest:?}");
    let error = result
        .err()
        .ok_or("a parked transfer ends the session with its cause")?;
    assert!(
        error.to_string().contains("VIDAS transfer parked"),
        "{error}"
    );
    let mut receipts = journal(&store).await?;
    receipts.sort();
    assert_eq!(
        receipts,
        [
            (
                Vec::new(),
                Some(crate::machine::vidas::INCOMPLETE_REASON.to_owned())
            ),
            (vec![5], None),
        ],
        "the ENQ chunk is journaled once and the stop parks the open transfer"
    );
    store.shutdown(crate::deadline()?).await?;
    Ok(())
}

/// Risks 2 and 3 of the one-runner step: a stop seen between two bytes of one
/// chunk parks exactly the dialog's partial input with the cancelled reason,
/// stops before the next byte, and never stores or acknowledges a message whose
/// last byte arrived with the stop. The connection never opened, so any write
/// attempt would fail the feed instead of returning `Stop`.
/// Source: AGENTS.md safety rules 1 and 2; ADR 0003; POCT01-A2 dialog custody.
// ADR 0003
#[tokio::test]
async fn poct_stop_mid_chunk_parks_without_acknowledging() -> Result<(), crate::Error> {
    let hello = peer::hello("hello").into_bytes();
    let middle = hello.len() / 2;
    let last = hello.len() - 1;
    // (bytes fed before the stop, chunk fed after it, expected parked bytes)
    let cases = [
        (
            hello.get(..middle).ok_or("split")?.to_vec(),
            hello.get(middle..).ok_or("split")?.to_vec(),
            hello.get(..=middle).ok_or("split")?.to_vec(),
        ),
        (
            hello.get(..last).ok_or("split")?.to_vec(),
            [hello.get(last..).ok_or("split")?, b"<DST.R01>"].concat(),
            hello.clone(),
        ),
    ];
    for (before, after, parked) in cases {
        let temp = tempfile::tempdir()?;
        let (program, mut store) = synthetic(
            temp.path(),
            include_str!("../../../../../core/config/examples/poct.toml"),
        )
        .await?;
        let machine = program.machines().first().ok_or("synthetic machine")?;
        let connection = intake::ConnectionEvidence::new(machine)?;
        let analyte_config::Stack::Poct(settings) = machine.snapshot.effective().stack() else {
            return Err("POCT settings".into());
        };
        let (mut conn, _io) = analyte_transport::connection(analyte_transport::Limits::new(
            4,
            Duration::from_secs(1),
        )?);
        let (signal, stop) = watch::channel(false);
        let mut host = poct::Host::open(settings)?;
        let mut session = Session::new(&connection, settings.as_ref(), &store, &mut conn, stop);
        let flow = feed(&mut host, &mut session, std::time::Instant::now(), before).await?;
        assert_eq!(flow, Flow::Continue);
        assert!(
            journal(&store).await?.is_empty(),
            "a partial message is not parked"
        );
        signal.send(true)?;
        let flow = feed(&mut host, &mut session, std::time::Instant::now(), after).await?;
        assert_eq!(flow, Flow::Stop, "the stop ends the chunk without a write");
        let mut result = Ok(());
        host.close(&mut session, &mut result).await?;
        result?;
        assert_eq!(
            journal(&store).await?,
            [(parked, Some(poct::CANCELLED_REASON.to_owned()))],
            "only the fed input is parked, once, and nothing is stored as accepted"
        );
        store.shutdown(crate::deadline()?).await?;
    }
    Ok(())
}
