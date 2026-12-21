/* cino-ui web mobile layer, optional script (0.14.2). mobile.css works
   without it; app.js does the tabs (role="tablist" + aria-controls).
   - A .cino-m-nav--floating bar gets data-minimized while the page scrolls
     down, and loses it on the way up.
   - A .cino-m-appbar--large bar gets data-collapsed once the page's
     .cino-m-large-title has scrolled under it; other app bars get
     data-raised when the page is not at the top.
   - [data-cino-select="<tab id>"] (the search button) selects that tab.
   - Swipe left or right on .cino-m-main moves between tabs (phones).
   - [data-cino-sheet-open="<dialog id>"] opens a .cino-m-sheet as a modal;
     [data-cino-sheet-close], a tap on the scrim, Esc or dragging the
     grabber down closes it.
   - .cino-m-nav__toggle folds and opens the rail (840px and up). */
(function () {
  function $(sel, el) { return (el || document).querySelector(sel); }
  function $$(sel, el) { return Array.prototype.slice.call((el || document).querySelectorAll(sel)); }

  // ---- Scroll: minimize the floating bar, collapse the large title ----
  var lastY = 0;
  function onScroll() {
    var y = window.scrollY;
    var nav = $(".cino-m-nav--floating");
    if (nav) {
      if (y > lastY + 6 && y > 80) nav.setAttribute("data-minimized", "");
      else if (y < lastY - 6 || y <= 0) nav.removeAttribute("data-minimized");
    }
    if (Math.abs(y - lastY) > 6 || y <= 0) lastY = y;
    $$(".cino-m-appbar").forEach(function (bar) {
      var page = bar.closest(".cino-m-page");
      if (page && page.hidden) return;
      if (bar.classList.contains("cino-m-appbar--large")) {
        var big = $(".cino-m-large-title", page || document);
        var collapsed = big ? big.getBoundingClientRect().bottom <= bar.getBoundingClientRect().bottom + 2 : y > 0;
        bar.toggleAttribute("data-collapsed", collapsed);
      } else {
        bar.toggleAttribute("data-raised", y > 0);
      }
    });
  }
  window.addEventListener("scroll", onScroll, { passive: true });

  // A new tab starts at the top with the full bar.
  document.addEventListener("cino-tab", function (e) {
    if (!e.target.closest || !e.target.closest(".cino-m-nav")) return;
    window.scrollTo(0, 0);
    lastY = 0;
    var nav = $(".cino-m-nav--floating");
    if (nav) nav.removeAttribute("data-minimized");
    onScroll();
  });

  // ---- Clicks: search button, sheets, rail toggle ----
  document.addEventListener("click", function (e) {
    var t = e.target.closest ? e.target : e.target.parentElement;
    var pick = t.closest("[data-cino-select]");
    if (pick) {
      var tab = document.getElementById(pick.getAttribute("data-cino-select"));
      if (tab) {
        tab.click();
        // A search tab opens with its field ready; else the tab takes focus.
        var panel = document.getElementById(tab.getAttribute("aria-controls"));
        var field = panel && panel.querySelector('input[type="search"]');
        (field || tab).focus();
      }
      return;
    }
    var open = t.closest("[data-cino-sheet-open]");
    if (open) {
      var sheet = document.getElementById(open.getAttribute("data-cino-sheet-open"));
      if (sheet && sheet.showModal && !sheet.open) {
        sheet.style.removeProperty("--cino-m-drag");
        sheet.showModal();
      }
      return;
    }
    var close = t.closest("[data-cino-sheet-close]");
    if (close) { var d = close.closest("dialog"); if (d) d.close(close.value || ""); return; }
    // A tap on the scrim: the click lands on the dialog itself, outside its box.
    if (t.matches && t.matches("dialog.cino-m-sheet[open]")) {
      var r = t.getBoundingClientRect();
      if (e.clientY < r.top || e.clientY > r.bottom || e.clientX < r.left || e.clientX > r.right) t.close("");
      return;
    }
    var toggle = t.closest(".cino-m-nav__toggle");
    if (toggle) {
      var folded = document.body.toggleAttribute("data-rail-collapsed");
      toggle.setAttribute("aria-expanded", folded ? "false" : "true");
    }
  });

  // ---- Grabber: drag the sheet down to close it ----
  var drag = null;
  document.addEventListener("pointerdown", function (e) {
    var g = e.target.closest && e.target.closest(".cino-m-sheet__grabber");
    if (!g) return;
    var sheet = g.closest(".cino-m-sheet");
    drag = { sheet: sheet, y: e.clientY, h: sheet.getBoundingClientRect().height, d: 0 };
    g.setPointerCapture(e.pointerId);
  });
  document.addEventListener("pointermove", function (e) {
    if (!drag) return;
    drag.d = Math.max(0, e.clientY - drag.y);
    drag.sheet.style.setProperty("--cino-m-drag", drag.d + "px");
  });
  function endDrag() {
    if (!drag) return;
    var s = drag.sheet;
    if (drag.d > drag.h * 0.3) s.close("");
    s.style.removeProperty("--cino-m-drag");
    drag = null;
  }
  document.addEventListener("pointerup", endDrag);
  document.addEventListener("pointercancel", endDrag);

  // ---- Swipe between tabs on phones ----
  var touch = null;
  document.addEventListener("touchstart", function (e) {
    if (e.touches.length !== 1 || !e.target.closest(".cino-m-main")) return;
    if (e.target.closest("input, textarea, select, [data-cino-no-swipe]")) return;
    touch = { x: e.touches[0].clientX, y: e.touches[0].clientY };
  }, { passive: true });
  document.addEventListener("touchend", function (e) {
    if (!touch) return;
    var p = e.changedTouches[0], dx = p.clientX - touch.x, dy = p.clientY - touch.y;
    touch = null;
    if (window.innerWidth >= 600 || Math.abs(dx) < 64 || Math.abs(dx) < 2 * Math.abs(dy)) return;
    var tabs = $$(".cino-m-nav [role=tab]");
    var i = tabs.findIndex(function (t) { return t.getAttribute("aria-selected") === "true"; });
    var j = dx < 0 ? i + 1 : i - 1;
    if (i >= 0 && j >= 0 && j < tabs.length) tabs[j].click();
  }, { passive: true });

  document.addEventListener("DOMContentLoaded", function () {
    var toggle = $(".cino-m-nav__toggle");
    if (toggle) toggle.setAttribute("aria-expanded", document.body.hasAttribute("data-rail-collapsed") ? "false" : "true");
    onScroll();
  });
})();
