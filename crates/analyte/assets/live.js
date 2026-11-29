// live.js: keeps a signed-in Analyte page current without a reload (ADR 0018).
//
// Every page works fully without this script: each value is written by the
// server, and the live view fetches the same page again and swaps the parts
// marked data-live-region when the server says something it shows has changed.
// It listens to /events (server-sent events), which carry only which areas
// changed and the time; never page content, values or patient data.
//
// The sidebar says "Live · 10:45:12" while connected and goes back to "Page
// loaded 10:45" when the stream drops; it then retries after 1, 2, 4 ... 30 s.
// A region under the pointer, holding the keyboard focus or an open
// disclosure waits until the reader leaves it, so nothing moves under them.
// Motion follows the design's CSS, which turns it off for reduced motion.
'use strict';
(function () {
  // The page-change cross-fade is the browser's own (app.css). When a page
  // change starts before the last one has settled, Chromium skips the fade
  // and rejects a promise no page script can reach ("Transition was aborted
  // because of invalid state. Page already revealed"). Nothing failed: the
  // page shows without the fade. This script starts no transition, so only
  // that rejection is marked handled; every other one is still reported.
  window.addEventListener('unhandledrejection', function (event) {
    var reason = event.reason;
    if (reason instanceof DOMException && /^Transition was (aborted|skipped)/.test(reason.message)) event.preventDefault();
  });
  // Loading the recording list is audited. Refresh it only when requested.
  if (document.querySelector('[data-recordings]')) return;
  var meta = document.querySelector('.engine__meta');
  var dot = document.querySelector('.engine .live-dot');
  var say = document.getElementById('live-say');
  if (!meta || !dot || !window.EventSource || !window.fetch || !window.DOMParser) return;
  var shows = (document.body.getAttribute('data-live') || '').split(' ');
  var loaded = meta.textContent;
  var wait = 1000;
  var dropped = false;
  var paused = false;
  var busy = false;
  var again = false;
  var said = '';
  var actions;

  function setLive(on) {
    var pill = document.querySelector('[data-live-pill]');
    var pause = document.querySelector('[data-live-pause]');
    dot.classList.toggle('live-dot--still', !on);
    if (pill) pill.hidden = !on;
    if (pause) {
      pause.hidden = !on;
      pause.setAttribute('aria-pressed', paused ? 'true' : 'false');
      if (actions) pause.textContent = paused ? actions.resume : actions.pause;
    }
  }

  // Whether someone typed or chose something the page does not hold yet.
  function edited(region) {
    return Array.prototype.some.call(region.querySelectorAll('input, textarea, select'), function (field) {
      if (field.tagName === 'SELECT') {
        // Without a `selected` option the page's choice is the first one.
        var chosen = 0;
        for (var i = 0; i < field.options.length; i++) {
          if (field.options[i].defaultSelected) { chosen = i; break; }
        }
        return field.selectedIndex !== chosen;
      }
      return field.type === 'checkbox' || field.type === 'radio' ? field.checked !== field.defaultChecked : field.value !== field.defaultValue;
    });
  }

  // A region is left alone while it is under the pointer, holds the focus,
  // an open disclosure or dialog, or something typed but not sent.
  function settled(region) {
    return !region.matches(':hover') &&
      !(document.activeElement && document.activeElement !== document.body && region.contains(document.activeElement)) &&
      !region.querySelector('details[open], .scrim') &&
      !edited(region);
  }

  function swap(fresh) {
    var waiting = false;
    var regions = document.querySelectorAll('[data-live-region]');
    for (var i = 0; i < regions.length; i++) {
      var region = regions[i];
      var name = region.getAttribute('data-live-region');
      var next = fresh.querySelector('[data-live-region="' + name + '"]');
      if (!next || next.innerHTML === region.innerHTML) continue;
      if (!settled(region)) { waiting = true; continue; }
      var known = {};
      region.querySelectorAll('[data-key]').forEach(function (line) { known[line.getAttribute('data-key')] = true; });
      region.replaceChildren.apply(region, Array.prototype.slice.call(document.importNode(next, true).childNodes));
      if (Object.keys(known).length) {
        region.querySelectorAll('[data-key]').forEach(function (line) {
          if (!known[line.getAttribute('data-key')]) line.classList.add('feed__line--new');
        });
      }
    }
    var freshMeta = fresh.querySelector('.engine__meta');
    if (freshMeta) loaded = freshMeta.textContent;
    setLive(true);
    return waiting;
  }

  function refresh() {
    if (paused || busy) { again = true; return; }
    busy = true;
    again = false;
    fetch(location.href, { credentials: 'same-origin', headers: { Accept: 'text/html' } })
      .then(function (answer) { return answer.ok ? answer.text() : null; })
      .then(function (html) {
        if (html === null) return;
        var waiting = swap(new DOMParser().parseFromString(html, 'text/html'));
        if (say && said) { say.textContent = said; said = ''; }
        if (waiting) again = true;
      })
      .catch(function () { again = true; })
      .then(function () { busy = false; });
  }

  // A reader who leaves a waiting region, or presses Resume, gets the update.
  function left() { setTimeout(function () { if (again && !busy) refresh(); }, 0); }
  document.querySelectorAll('[data-live-region]').forEach(function (region) {
    region.addEventListener('mouseleave', left);
    region.addEventListener('focusout', left);
  });
  document.addEventListener('click', function (event) {
    var pause = event.target.closest && event.target.closest('[data-live-pause]');
    if (!pause) return;
    paused = !paused;
    setLive(true);
    if (!paused && again) refresh();
  });

  function connect() {
    var source = new EventSource('/events');
    source.addEventListener('live', function (event) {
      var news = JSON.parse(event.data);
      wait = 1000;
      actions = news;
      meta.textContent = news.line;
      setLive(true);
      // Every signed-in page's sidebar shows the Needs review count.
      var mine = news.changed.filter(function (area) { return area === 'count' || shows.indexOf(area) >= 0; });
      if (mine.length) said = news.updated;
      // After a drop, read the page once: changes made meanwhile were not sent.
      if (mine.length || dropped) { dropped = false; refresh(); }
    });
    // The stream reached its lifetime: open a new one at once.
    source.addEventListener('bye', function () { source.close(); connect(); });
    source.onerror = function () {
      source.close();
      dropped = true;
      meta.textContent = loaded;
      setLive(false);
      setTimeout(connect, wait);
      wait = Math.min(wait * 2, 30000);
    };
  }
  connect();
}());
(function () {
  const page = document.querySelector('[data-recordings]');
  if (!page || !window.fetch || !window.URL.createObjectURL) return;

  page.onsubmit = function (event) {
    const form = event.target;
    if (!form.matches('[data-recording-copy]')) return;
    download(form);
    // Cancel the native form only when this script can handle the download.
    return false;
  };

  async function download(form) {
    const button = form.querySelector('button[type="submit"]');
    if (button.disabled) return;
    const status = form.querySelector('[data-copy-status]');
    status.textContent = status.dataset.preparing;
    button.disabled = true;
    try {
      const answer = await fetch(form.action, {
        method: 'POST',
        body: new URLSearchParams(new FormData(form))
      });
      const disposition = answer.headers.get('Content-Disposition') || '';
      const attachment = /^attachment; filename\*=UTF-8''(.+)$/.exec(disposition);
      if (!answer.ok || !attachment) {
        const refusal = new DOMParser().parseFromString(await answer.text(), 'text/html');
        const detail = refusal.querySelector('main .alert__text, main .details pre');
        status.textContent = detail ? status.dataset.failed + ' ' + detail.textContent : status.dataset.failed;
        return;
      }
      const file = document.createElement('a');
      file.download = decodeURIComponent(attachment[1]);
      const url = URL.createObjectURL(await answer.blob());
      file.href = url;
      file.click();
      // Give the browser time to start the native save before dropping the URL.
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      status.textContent = status.dataset.ready;
    } catch {
      status.textContent = status.dataset.failed;
    } finally {
      button.disabled = false;
    }
  }
}());
