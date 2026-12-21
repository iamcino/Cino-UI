/* cino-ui web: carousel (0.14.1, optional; the slides show stacked without it).
   For every element with `data-cino-carousel` (see components.css):
   - names it as a carousel (aria-roledescription) and each slide
     "2 trên 3: <name>" (data-name, or the slide's first heading);
   - adds Previous / Next buttons, one dot per slide and, when the
     carousel has `data-autoplay="<ms>"`, a Pause / Play button;
   - autoplay waits while the pointer is over it or focus is inside, stops
     for good once the person pauses it or picks a slide, and never runs
     under prefers-reduced-motion or in a hidden tab;
   - the slides out of view are `inert`, so Tab and screen readers stay on
     the visible one; swipe left / right on touch screens.
   Words follow <html lang> (vi or en). Override with data-label-prev,
   data-label-next, data-label-pause, data-label-play, data-label-of,
   data-label-dots. Icons come from the kit sprite next to this script
   (icons/sprite.svg), or from data-icons="<sprite url>".
   Load it with `defer`: <script src="cino-ui/carousel.js" defer></script> */
(function () {
  var script = document.currentScript;
  var spriteDefault = script && script.src ? script.src.replace(/[^/]*$/, "") + "icons/sprite.svg" : "icons/sprite.svg";
  var WORDS = {
    vi: { prev: "Slide trước", next: "Slide sau", pause: "Tạm dừng tự chuyển", play: "Chạy tiếp tự chuyển", of: "trên", dots: "Chọn slide", carousel: "khung trượt", slide: "slide" },
    en: { prev: "Previous slide", next: "Next slide", pause: "Pause rotation", play: "Resume rotation", of: "of", dots: "Choose slide", carousel: "carousel", slide: "slide" }
  };
  var reduced = window.matchMedia ? window.matchMedia("(prefers-reduced-motion: reduce)") : { matches: false };

  function icon(sprite, name) {
    var ns = "http://www.w3.org/2000/svg";
    var svg = document.createElementNS(ns, "svg");
    svg.setAttribute("class", "cino-icon");
    svg.setAttribute("aria-hidden", "true");
    var use = document.createElementNS(ns, "use");
    use.setAttribute("href", sprite + "#cino-" + name);
    svg.appendChild(use);
    return svg;
  }
  function button(cls, label, sprite, name) {
    var b = document.createElement("button");
    b.type = "button";
    b.className = cls;
    b.setAttribute("aria-label", label);
    if (name) b.appendChild(icon(sprite, name));
    return b;
  }

  function setup(root) {
    var track = root.querySelector(".cino-carousel__track");
    if (!track) return;
    var slides = Array.prototype.filter.call(track.children, function (s) { return s.classList.contains("cino-carousel__slide"); });
    var n = slides.length;
    if (n < 2) return;
    var lang = (document.documentElement.lang || "en").slice(0, 2) === "vi" ? "vi" : "en";
    var w = {};
    Object.keys(WORDS[lang]).forEach(function (k) { w[k] = root.getAttribute("data-label-" + k) || WORDS[lang][k]; });
    var sprite = root.getAttribute("data-icons") || spriteDefault;
    var delay = parseInt(root.getAttribute("data-autoplay") || "0", 10);
    var index = 0;
    var stopped = !(delay > 0);   // the person paused it, or no autoplay
    var held = false;             // hover or focus inside
    var timer = null;

    root.setAttribute("aria-roledescription", w.carousel);
    if (!root.hasAttribute("role")) root.setAttribute("role", "region");
    var names = slides.map(function (s, i) {
      var h = s.querySelector("h1, h2, h3, h4");
      var name = s.getAttribute("data-name") || (h ? h.textContent.trim() : String(i + 1));
      s.setAttribute("role", "group");
      s.setAttribute("aria-roledescription", w.slide);
      s.setAttribute("aria-label", (i + 1) + " " + w.of + " " + n + ": " + name);
      return name;
    });

    var controls = document.createElement("div");
    controls.className = "cino-carousel__controls";
    var prev = button("cino-icon-button cino-carousel__prev", w.prev, sprite, "chevron-left");
    var next = button("cino-icon-button cino-carousel__next", w.next, sprite, "chevron-right");
    var dotsBox = document.createElement("div");
    dotsBox.className = "cino-carousel__dots";
    dotsBox.setAttribute("role", "group");
    dotsBox.setAttribute("aria-label", w.dots);
    var dots = names.map(function (name, i) {
      var d = button("cino-carousel__dot", (i + 1) + " " + w.of + " " + n + ": " + name);
      d.addEventListener("click", function () { stop(); go(i, true); });
      dotsBox.appendChild(d);
      return d;
    });
    controls.appendChild(prev);
    controls.appendChild(dotsBox);
    controls.appendChild(next);
    var pause = null;
    if (delay > 0) {
      pause = button("cino-icon-button cino-carousel__pause", w.pause, sprite, "pause");
      controls.appendChild(pause);
      pause.addEventListener("click", function () {
        if (stopped) { stopped = false; schedule(); } else { stop(); }
        syncPause();
      });
    }
    // Under the slides, in reading order. Focus inside the carousel
    // already holds autoplay, so Tab never chases a moving slide.
    track.parentNode.insertBefore(controls, track.nextSibling);

    var live = document.createElement("div");
    live.className = "cino-visually-hidden";
    live.setAttribute("aria-live", "polite");
    root.appendChild(live);

    function syncPause() {
      if (!pause) return;
      var running = !stopped;
      pause.setAttribute("aria-label", running ? w.pause : w.play);
      pause.replaceChild(icon(sprite, running ? "pause" : "play"), pause.firstChild);
    }
    function go(i, announce) {
      index = (i + n) % n;
      root.style.setProperty("--cino-carousel-index", index);
      slides.forEach(function (s, k) {
        var off = k !== index;
        s.inert = off;
        if (off) s.setAttribute("aria-hidden", "true"); else s.removeAttribute("aria-hidden");
      });
      dots.forEach(function (d, k) { d.setAttribute("aria-current", k === index ? "true" : "false"); });
      // Announce only changes the person made; autoplay stays quiet.
      if (announce) live.textContent = slides[index].getAttribute("aria-label");
      schedule();
    }
    function stop() { stopped = true; clearTimeout(timer); syncPause(); }
    function schedule() {
      clearTimeout(timer);
      if (stopped || held || reduced.matches || document.hidden) return;
      timer = setTimeout(function () { go(index + 1, false); }, delay);
    }
    prev.addEventListener("click", function () { stop(); go(index - 1, true); });
    next.addEventListener("click", function () { stop(); go(index + 1, true); });

    root.addEventListener("pointerenter", function (e) { if (e.pointerType === "mouse") { held = true; schedule(); } });
    root.addEventListener("pointerleave", function (e) { if (e.pointerType === "mouse") { held = false; schedule(); } });
    root.addEventListener("focusin", function () { held = true; schedule(); });
    root.addEventListener("focusout", function (e) { if (!root.contains(e.relatedTarget)) { held = false; schedule(); } });
    document.addEventListener("visibilitychange", schedule);
    if (reduced.addEventListener) reduced.addEventListener("change", schedule);
    root.addEventListener("keydown", function (e) {
      if (!controls.contains(e.target)) return;
      if (e.key === "ArrowLeft") { stop(); go(index - 1, true); e.preventDefault(); }
      else if (e.key === "ArrowRight") { stop(); go(index + 1, true); e.preventDefault(); }
    });

    // Swipe: follow the finger, then settle on the nearer slide.
    var startX = null, startY = 0, dx = 0, width = 1;
    track.addEventListener("pointerdown", function (e) {
      if (e.pointerType === "mouse") return;
      startX = e.clientX; startY = e.clientY; dx = 0; width = track.clientWidth || 1;
    });
    track.addEventListener("pointermove", function (e) {
      if (startX === null) return;
      dx = e.clientX - startX;
      if (!root.hasAttribute("data-dragging")) {
        if (Math.abs(e.clientY - startY) > Math.abs(dx)) { startX = null; return; }
        if (Math.abs(dx) < 8) return;
        root.setAttribute("data-dragging", "");
      }
      track.style.transform = "translateX(" + (-index * width + dx) + "px)";
    });
    function end() {
      if (startX === null) return;
      startX = null;
      var dragged = root.hasAttribute("data-dragging");
      root.removeAttribute("data-dragging");
      track.style.transform = "";
      if (dragged && Math.abs(dx) > width * 0.2) { stop(); go(index + (dx < 0 ? 1 : -1), true); }
    }
    track.addEventListener("pointerup", end);
    track.addEventListener("pointercancel", end);

    root.setAttribute("data-ready", "");
    syncPause();
    go(0, false);
  }

  function init() { document.querySelectorAll("[data-cino-carousel]").forEach(setup); }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init);
  else init();
})();
