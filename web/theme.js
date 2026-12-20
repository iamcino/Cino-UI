/* cino-ui web: light/dark switch (optional, 0.12).
   Without this script the page follows the system theme. With it, a button
   carrying `data-cino-theme-toggle` switches between light and dark and the
   choice is kept in localStorage ("cino-theme"). Load it in <head> so the
   saved theme applies before the first paint:
     <script src="cino-ui/theme.js"></script>
   The button needs an aria-label; the script keeps aria-pressed in step
   (pressed = dark). */
(function () {
  var KEY = "cino-theme";
  var root = document.documentElement;
  function saved() {
    try { return localStorage.getItem(KEY); } catch (e) { return null; }
  }
  function current() {
    var t = root.getAttribute("data-theme");
    if (t === "light" || t === "dark") return t;
    return window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
  }
  function sync() {
    var dark = current() === "dark";
    document.querySelectorAll("[data-cino-theme-toggle]").forEach(function (b) {
      b.setAttribute("aria-pressed", dark ? "true" : "false");
    });
  }
  var s = saved();
  if (s === "light" || s === "dark") root.setAttribute("data-theme", s);
  document.addEventListener("click", function (e) {
    var b = e.target.closest && e.target.closest("[data-cino-theme-toggle]");
    if (!b) return;
    var next = current() === "dark" ? "light" : "dark";
    root.setAttribute("data-theme", next);
    try { localStorage.setItem(KEY, next); } catch (err) { /* private mode */ }
    sync();
  });
  document.addEventListener("DOMContentLoaded", sync);
})();
