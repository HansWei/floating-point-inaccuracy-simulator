// Injected by the desktop app only when FPIS_SELFTEST is set (see main.rs).
// It plays a little, saves, exports a save file and reports what it saw.
(function () {
  if (window.__fpisSelftest) return;
  window.__fpisSelftest = true;
  var report = { errors: [] };
  var PREFIX = "floating-point-inaccuracy-simulator/";

  function wait(ms) { return new Promise(function (r) { setTimeout(r, ms); }); }
  async function until(test, ms) {
    for (var waited = 0; waited < ms; waited += 50) {
      if (test()) return true;
      await wait(50);
    }
    return false;
  }
  function saveKeys() {
    var keys = [];
    for (var i = 0; i < localStorage.length; i++) {
      var k = localStorage.key(i);
      if (k.indexOf(PREFIX) === 0 && /\/save\.json$/.test(k)) keys.push(k);
    }
    return keys;
  }
  function modalOpen() {
    var m = document.querySelector("[data-modal]");
    return m && !m.hidden;
  }
  function dialogButtons() {
    return document.querySelectorAll("[data-dialog-buttons] button");
  }
  async function closeModals() {
    for (var i = 0; i < 20 && modalOpen(); i++) {
      var b = dialogButtons();
      b[b.length - 1].click();
      await wait(50);
    }
  }
  function send() {
    window.__TAURI_INTERNALS__.invoke("selftest_report", { report: JSON.stringify(report) });
  }

  (async function () {
    try {
      if (!(await until(function () { return window.fpis && window.fpis.game; }, 15000))) {
        throw new Error("game did not start");
      }
      report.title = document.title;
      report.href = location.href;
      report.userAgent = navigator.userAgent;
      report.lang = window.fpis.lang;
      var before = saveKeys();
      report.storedBefore = before.length ? localStorage.getItem(before[0]) : null;

      await closeModals();
      report.scoreBefore = String(window.fpis.game.score);
      var button = document.querySelector('[data-action="click"]');
      for (var i = 0; i < 5; i++) {
        button.click();
        await closeModals();
      }
      report.scoreAfter = String(window.fpis.game.score);
      report.saved = window.fpis.save();
      var keys = saveKeys();
      report.key = keys[0] || null;
      report.storedAfter = report.key ? localStorage.getItem(report.key) : null;

      var flashed = null;
      var flash = window.fpis.flash;
      window.fpis.flash = function (text) { flashed = text; return flash(text); };
      document.querySelector('[data-cmd="export"]').click();
      report.exportText = document.querySelector("[data-dialog-input]").value;
      dialogButtons()[1].click();
      await until(function () { return flashed !== null; }, 10000);
      report.flashed = flashed;
      report.status = document.querySelector("[data-status]").textContent;
      await closeModals();
    } catch (err) {
      report.errors.push(String(err && err.stack || err));
    }
    send();
  })();
})();
