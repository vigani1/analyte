//! Tests reply deadlines against the ASTM host and a stalled store owner.
use super::*;
use analyte_framing::astm::{ACK, ENQ, FrameNumber, Limit, NAK, encode};
use tokio::io::AsyncReadExt as _;

// LIS01-A2 §§6.5.2.3 and 6.5.2.5, Biolyte Service Manual V4.2A Appendix VI §2.2,
// Roche cobas e 411 HIM v2.3 §5 pp. 18–20, and ADRs 0003 and 0010.
#[tokio::test]
async fn stalled_frame_storage_leaves_time_for_nak() -> Result<(), crate::Error> {
    let temp = tempfile::tempdir()?;
    let path = analyte_fixtures::write_machine(
        temp.path(),
        &analyte_fixtures::astm_tcp(),
        "127.0.0.1:5600",
    )?;
    let program = crate::installation::config::Program::load(&path)?;
    let mut store =
        crate::runtime::service::open_store(&program, Box::new(analyte_fixtures::UnlimitedSpace))
            .await?;
    let machine = program
        .machines()
        .first()
        .ok_or("missing synthetic machine")?;
    let evidence = intake::ConnectionEvidence::new(machine)?;
    let analyte_config::Stack::Astm(analyte_config::RecordTransport::Stream(settings)) =
        machine.snapshot.effective().stack()
    else {
        return Err("missing ASTM settings".into());
    };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let mut peer = tokio::net::TcpStream::connect(listener.local_addr()?).await?;
    let (stream, _) = listener.accept().await?;
    let (mut conn, side) =
        analyte_transport::connection(analyte_transport::Limits::new(4, Duration::from_secs(30))?);
    let cancel = conn.cancellation();
    let (_stop, mut stop) = watch::channel(false);
    let mut host = Host::open(&evidence, settings, &store)?;

    let exchange = async {
        conn.receive().await?;
        host.receive_bytes(vec![ENQ], Some(Instant::now()), &mut conn, &mut stop)
            .await?;
        assert_eq!(peer.read_u8().await?, ACK);

        refuse_late_frame(&mut host, &mut conn, &mut stop, &mut peer).await
    };
    let session = async {
        let result = exchange.await;
        cancel.cancel();
        result
    };
    let (session, pump) = tokio::time::timeout(analyte_fixtures::HANG_GUARD, async {
        tokio::join!(session, analyte_transport::tcp::pump(stream, side))
    })
    .await?;
    session?;
    pump?;
    drop(host);
    store
        .shutdown(crate::storage_deadline(
            tokio::time::Instant::now().into_std(),
            Duration::from_secs(5),
        )?)
        .await?;
    Ok(())
}

async fn refuse_late_frame(
    host: &mut Host<'_, '_>,
    conn: &mut analyte_transport::Connection,
    stop: &mut watch::Receiver<bool>,
    peer: &mut tokio::net::TcpStream,
) -> Result<(), crate::Error> {
    let (started, ready) = tokio::sync::oneshot::channel();
    let (release, blocked) = std::sync::mpsc::channel();
    let stall_until = crate::storage_deadline(Instant::now(), Duration::from_secs(30))?;
    let stall = host
        .store
        .request::<_, analyte_store::WorkerError>(stall_until, move |_| {
            let _ = started.send(());
            let _ = blocked.recv_timeout(Duration::from_secs(5));
            Ok(())
        });
    let frame = async {
        ready.await?;
        tokio::time::pause();
        // Feed both reads near the end of the storage window. The last
        // read completes the frame and sets its reply deadline.
        let at = tokio::time::Instant::now()
            .checked_sub(Duration::from_millis(12_990))
            .ok_or("frame arrival time")?;
        let frame = encode(b"R|synthetic\r", FrameNumber::FIRST, Limit::default())?
            .next()
            .ok_or("missing synthetic frame")?;
        let (&last, prefix) = frame.split_last().ok_or("empty synthetic frame")?;
        host.receive_bytes(prefix.to_vec(), Some(at.into_std()), conn, stop)
            .await?;
        let (received, ()) = tokio::join!(
            biased;
            host.receive_bytes(vec![last], Some(at.into_std()), conn, stop),
            tokio::time::advance(Duration::from_millis(10)),
        );
        assert!(matches!(received, Err(Error::CommitRefused(_))));
        assert!(at.elapsed() < Duration::from_secs(15));
        assert_eq!(peer.read_u8().await?, NAK);
        tokio::time::advance(Duration::from_millis(2_010)).await;
        assert!(at.elapsed() > Duration::from_secs(15));
        tokio::time::resume();
        release.send(())?;
        let mut result = received.map(|_| ());
        host.close(
            &mut Context {
                conn,
                stop: stop.clone(),
            },
            &mut result,
        )
        .await?;
        let kept = host
            .store
            .request::<_, analyte_store::OperatorError>(deadline()?, move |s| {
                for metadata in s.receipts("")? {
                    if s.raw(metadata.id)?.as_deref() == Some(frame.as_slice()) {
                        return Ok(true);
                    }
                }
                Ok(false)
            })
            .await?;
        assert!(kept, "the full split frame remains available for review");
        Ok::<_, crate::Error>(())
    };
    let (stalled, framed) = tokio::join!(stall, frame);
    framed?;
    stalled?;
    Ok(())
}
