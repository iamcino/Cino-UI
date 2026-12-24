/* cino-ui web: landing patterns. Optional: the tour, the terms, the bench and the bar. */
document.querySelectorAll("[data-cino-tour]").forEach(function (tour) {
  var tabs = Array.from(tour.querySelectorAll("[role=tab]"));
  function pick(tab, focus) {
    tabs.forEach(function (t) {
      var on = t === tab;
      t.setAttribute("aria-selected", on);
      t.tabIndex = on ? 0 : -1;
      document.getElementById(t.getAttribute("aria-controls")).hidden = !on;
    });
    if (focus) tab.focus();
  }
  tabs.forEach(function (tab, i) {
    tab.addEventListener("click", function () { pick(tab); });
    tab.addEventListener("keydown", function (e) {
      var to = { ArrowDown: i + 1, ArrowRight: i + 1, ArrowUp: i - 1, ArrowLeft: i - 1, Home: 0, End: tabs.length - 1 }[e.key];
      if (to === undefined) return;
      e.preventDefault();
      pick(tabs[(to + tabs.length) % tabs.length], true);
    });
  });
});


/* Terms: a dotted word opens the words right after it. */
document.addEventListener("click", function (e) {
  var term = e.target.closest(".cino-lp-term");
  if (!term) return;
  var open = term.getAttribute("aria-expanded") !== "true";
  term.setAttribute("aria-expanded", open);
  term.nextElementSibling.hidden = !open;
});

/* Bench: a row is in one state (data-state). It shows the children whose
   data-when names that state, and a button moves it on (data-to).
   data-cino-hot on the bench lists the states that wait for the reader;
   data-cino-count="<state> <state>" shows how many rows are in them. */
document.querySelectorAll("[data-cino-bench]").forEach(function (bench) {
  var rows = Array.from(bench.querySelectorAll("li[data-state]"));
  var hot = (bench.dataset.cinoHot || "").split(" ");
  function draw() {
    rows.forEach(function (row) {
      row.toggleAttribute("data-hot", hot.includes(row.dataset.state));
      row.querySelectorAll("[data-when]").forEach(function (el) {
        el.hidden = !el.dataset.when.split(" ").includes(row.dataset.state);
      });
    });
    bench.querySelectorAll("[data-cino-count]").forEach(function (el) {
      var states = el.dataset.cinoCount.split(" ");
      el.textContent = rows.filter(function (row) { return states.includes(row.dataset.state); }).length;
    });
  }
  bench.addEventListener("click", function (e) {
    var button = e.target.closest("button[data-to]");
    if (!button) return;
    var row = button.closest("li[data-state]");
    row.dataset.state = button.dataset.to;
    draw();
    var next = row.querySelector("button[data-to]:not([hidden])");
    if (next) next.focus();
  });
  draw();
});

/* Bar: the link of the section being read is the current one, and one mark glides to it.
   Only links to a part of this page count. */
document.querySelectorAll(".cino-lp-bar").forEach(function (bar) {
  var links = new Map();
  bar.querySelectorAll("a[href^='#']").forEach(function (link) {
    var part = link.hash.length > 1 && document.getElementById(link.hash.slice(1));
    if (part) links.set(part, link);
  });
  if (!links.size || !("IntersectionObserver" in window)) return;
  var current = null;
  function mark() {
    bar.style.setProperty("--mark-on", current ? 1 : 0);
    if (!current) return;
    bar.style.setProperty("--mark-x", current.offsetLeft + "px");
    bar.style.setProperty("--mark-w", current.offsetWidth + "px");
  }
  /* A part is reached once its top is above the upper 40% of the window; the last one reached is read */
  var reached = new Set();
  var watch = new IntersectionObserver(function (seen) {
    seen.forEach(function (one) { reached[one.isIntersecting ? "add" : "delete"](one.target); });
    if (current) current.removeAttribute("aria-current");
    current = null;
    links.forEach(function (link, part) { if (reached.has(part)) current = link; });
    if (current) current.setAttribute("aria-current", "true");
    mark();
  }, { rootMargin: "100000px 0px -60% 0px" });
  links.forEach(function (link, part) { watch.observe(part); });
  bar.setAttribute("data-glide", "");
  new ResizeObserver(mark).observe(bar);
});

/* Bar: out of the way while the reader goes down, back at the first move up */
document.querySelectorAll(".cino-lp-bar").forEach(function (bar) {
  var last = window.scrollY;
  window.addEventListener("scroll", function () {
    var y = window.scrollY;
    if (Math.abs(y - last) < 8) return;
    bar.toggleAttribute("data-away", y > last && y > 200);
    last = y;
  }, { passive: true });
});
