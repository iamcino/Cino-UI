/* cino-ui web: theme switch (optional, 0.12; three modes since 0.14.1).
   Without this script the page follows the system theme. Load it in <head>
   so the saved theme applies before the first paint:
     <script src="cino-ui/theme.js"></script>

   Two kinds of button:
   - `data-cino-theme-cycle` (0.14.1): an icon button that goes
     Auto -> Light -> Dark -> Auto. Put the three kit icons in it; the
     CSS shows the one for the current mode (from data-theme, so the right
     icon is there at first paint) and the script sets aria-label and title ("Giao diện: Tự động", "Theme: Dark", ...):
       <button class="cino-icon-button" type="button" data-cino-theme-cycle>
         <svg class="cino-icon" data-mode="auto" aria-hidden="true"><use href="cino-ui/icons/sprite.svg#cino-dark-theme"/></svg>
         <svg class="cino-icon" data-mode="light" aria-hidden="true"><use href="cino-ui/icons/sprite.svg#cino-sun"/></svg>
         <svg class="cino-icon" data-mode="dark" aria-hidden="true"><use href="cino-ui/icons/sprite.svg#cino-moon"/></svg>
       </button>
     Auto removes the saved choice and `data-theme`, so the page follows
     the system again.
   - `data-cino-theme-toggle` (0.12): switches light <-> dark, with
     aria-pressed (pressed = dark). The button needs its own aria-label.

   Settings on the script tag: `data-key="cw-theme"` (localStorage key,
   default "cino-theme"). Words follow <html lang> (vi or en); override with
   data-label-auto / -light / -dark / -prefix on the button.

   API for sites that also keep the choice elsewhere (a cookie shared by
   two domains, say):
     CinoTheme.get()            -> "auto" | "light" | "dark"
     CinoTheme.set(mode)        applies and saves (auto clears)
     CinoTheme.onChange(fn)     fn(mode) after every change made here */
(function () {
  var script = document.currentScript;
  var KEY = (script && script.getAttribute("data-key")) || "cino-theme";
  var root = document.documentElement;
  var listeners = [];
  var WORDS = {
    vi: { prefix: "Giao diện", auto: "Tự động", light: "Sáng", dark: "Tối" },
    en: { prefix: "Theme", auto: "Auto", light: "Light", dark: "Dark" }
  };
  function saved() {
    try { return localStorage.getItem(KEY); } catch (e) { return null; }
  }
  function mode() {
    var t = root.getAttribute("data-theme");
    return t === "light" || t === "dark" ? t : "auto";
  }
  function effective() {
    var m = mode();
    if (m !== "auto") return m;
    return window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  function words(el) {
    var lang = (root.lang || "en").slice(0, 2) === "vi" ? "vi" : "en";
    var w = {};
    Object.keys(WORDS[lang]).forEach(function (k) { w[k] = el.getAttribute("data-label-" + k) || WORDS[lang][k]; });
    return w;
  }
  function sync() {
    var m = mode();
    var dark = effective() === "dark";
    document.querySelectorAll("[data-cino-theme-toggle]").forEach(function (b) {
      b.setAttribute("aria-pressed", dark ? "true" : "false");
    });
    document.querySelectorAll("[data-cino-theme-cycle]").forEach(function (b) {
      var w = words(b);
      var label = w.prefix + ": " + w[m];
      b.setAttribute("aria-label", label);
      b.setAttribute("title", label);
    });
  }
  function set(m, quiet) {
    if (m === "light" || m === "dark") {
      root.setAttribute("data-theme", m);
      try { localStorage.setItem(KEY, m); } catch (e) { /* private mode */ }
    } else {
      m = "auto";
      root.removeAttribute("data-theme");
      try { localStorage.removeItem(KEY); } catch (e) { /* private mode */ }
    }
    sync();
    if (!quiet) listeners.forEach(function (fn) { try { fn(m); } catch (e) { /* a site bug stays its own */ } });
  }

  var s = saved();
  if (s === "light" || s === "dark") root.setAttribute("data-theme", s);
  document.addEventListener("click", function (e) {
    if (!e.target.closest) return;
    var cycle = e.target.closest("[data-cino-theme-cycle]");
    if (cycle) {
      var m = mode();
      set(m === "auto" ? "light" : m === "light" ? "dark" : "auto");
      return;
    }
    var b = e.target.closest("[data-cino-theme-toggle]");
    if (b) set(effective() === "dark" ? "light" : "dark");
  });
  // Auto follows a system change while the page is open.
  if (window.matchMedia) {
    var mq = window.matchMedia("(prefers-color-scheme: light)");
    if (mq.addEventListener) mq.addEventListener("change", sync);
  }
  document.addEventListener("DOMContentLoaded", sync);
  window.CinoTheme = {
    get: mode,
    set: function (m) { set(m); },
    onChange: function (fn) { if (typeof fn === "function") listeners.push(fn); }
  };
})();
