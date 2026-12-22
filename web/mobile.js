/* cino-ui web mobile layer, optional script (0.14.2). mobile.css works
   without it; app.js does the tabs (role="tablist" + aria-controls).
   Bars
   - A .cino-m-nav--floating bar gets data-minimized while the page scrolls
     down, and loses it on the way up.
   - A .cino-m-appbar--large bar gets data-collapsed once the page's
     .cino-m-large-title has scrolled under it; other app bars get
     data-raised when the page is not at the top.
   - [data-cino-select="<tab id>"] (the search button) selects that tab.
   - Swipe left or right on .cino-m-main moves between tabs (phones).
   - .cino-m-nav__toggle folds and opens the rail (840px and up).
   - The on-screen keyboard sets data-cino-keyboard on the body and
     --cino-m-keyboard where the browser does not resize the page.
   Layers (all <dialog>); the browser's or Android's Back closes the top one
   - [data-cino-sheet-open="<id>"] opens a .cino-m-sheet;
     [data-cino-sheet-close], a tap on the scrim, Esc or dragging the
     grabber down closes it.
   - [data-cino-page-open="<id>"] opens a .cino-m-subpage (or a
     .cino-m-search, .cino-m-intro); [data-cino-page-close] closes it. A
     sub-page in .cino-m-split docks beside the list from 600px.
   - .cino-m-search[data-cino-history="<key>"] keeps the last searches in
     localStorage and shows them while the field is empty.
   - .cino-m-intro[data-cino-once="<key>"] opens by itself the first time.
   Gestures; each sends an event the page listens for
   - .cino-m-swipe           "cino-swipe", detail.side "lead" or "trail"
   - [data-cino-hold]        "cino-hold": long press, right click, menu key
   - [data-cino-refresh]     "cino-refresh" from a pull; call detail.done()
   - .cino-m-chips           "cino-chips" (data-cino-single: at most one on)
   - .cino-m-otp             "cino-otp", detail.code, when all digits are in
   window.CinoMobile: open(dialog), close(dialog), snackbar({ text, action,
   onAction, duration }), haptic("tick" | "hold" | "success" | "warning"),
   haptics (set false to keep still). */
(function () {
  function $(sel, el) { return (el || document).querySelector(sel); }
  function $$(sel, el) { return Array.prototype.slice.call((el || document).querySelectorAll(sel)); }
  function fire(el, name, detail) { return el.dispatchEvent(new CustomEvent(name, { bubbles: true, detail: detail || {} })); }
  function english() { return /^en/i.test(document.documentElement.lang); }
  function t(vi, en) { return english() ? en : vi; }
  function store(key, value) {
    // Private windows can refuse storage; the page works without it.
    try {
      if (value === undefined) return JSON.parse(localStorage.getItem(key));
      localStorage.setItem(key, JSON.stringify(value));
    } catch (e) { return null; }
  }

  // ---- Touch feedback ----
  var PATTERNS = { tick: 8, hold: 25, success: [15, 60, 15], warning: 40 };
  function haptic(kind) {
    // Browsers refuse (and log) it before the first tap on the page.
    var tapped = !navigator.userActivation || navigator.userActivation.hasBeenActive;
    if (api.haptics && navigator.vibrate && tapped) navigator.vibrate(PATTERNS[kind] || PATTERNS.tick);
  }

  // ---- Layers and Back ----
  // `layers` holds the open dialogs, `depth` how many entries this page has
  // pushed on the history. sync() brings the second to the first; closing
  // one layer and opening another in one go moves nothing.
  var layers = [], depth = (history.state && history.state.cinoLayers) || 0, going = false, queued = false;
  function sync() {
    queued = false;
    if (going) return;
    while (depth < layers.length) {
      depth++;
      history.pushState({ cinoLayers: depth }, "");
    }
    if (depth > layers.length) {
      going = true;
      history.go(layers.length - depth);
    }
  }
  function later() { if (!queued) { queued = true; setTimeout(sync, 0); } }
  window.addEventListener("popstate", function (e) {
    depth = (e.state && e.state.cinoLayers) || 0;
    if (going) { going = false; later(); return; }
    while (layers.length > depth) {
      var top = layers[layers.length - 1];
      // An introduction goes one page back first.
      if (top.cinoBack && top.cinoBack()) break;
      layers.pop();
      top.close("");
    }
    later();
  });
  document.addEventListener("cancel", function (e) {
    if (e.target.cinoBack && e.target.cinoBack()) e.preventDefault();
  }, true);
  document.addEventListener("close", function (e) {
    // Closed and opened again before this event came: still a layer.
    var i = e.target.open ? -1 : layers.indexOf(e.target);
    if (i >= 0) { layers.splice(i, 1); later(); }
  }, true);

  var wide = window.matchMedia("(min-width: 600px)");
  function docks(d) { return wide.matches && d.classList.contains("cino-m-subpage") && !!d.closest(".cino-m-split"); }
  function open(d) {
    if (!d || !d.showModal || d.open) return;
    d.style.removeProperty("--cino-m-drag");
    if (docks(d)) { d.show(); return; }
    d.showModal();
    d.scrollTop = 0;
    layers.push(d);
    later();
    if (d.classList.contains("cino-m-search")) startSearch(d);
    if (d.classList.contains("cino-m-intro")) startIntro(d);
  }
  function close(d, value) { if (d && d.open) d.close(value || ""); }
  // A fold opened or closed: the sub-page changes between pane and page.
  wide.addEventListener("change", function () {
    $$(".cino-m-split > .cino-m-subpage[open]").forEach(function (d) { d.close(); open(d); });
  });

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
      if ((page && page.hidden) || bar.closest(".cino-m-subpage")) return;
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
  document.addEventListener("scroll", function (e) {
    if (!e.target.matches || !e.target.matches(".cino-m-subpage")) return;
    var bar = $(".cino-m-appbar", e.target);
    if (bar) bar.toggleAttribute("data-raised", e.target.scrollTop > 0);
  }, { passive: true, capture: true });

  // A new tab starts at the top with the full bar.
  document.addEventListener("cino-tab", function (e) {
    if (!e.target.closest || !e.target.closest(".cino-m-nav")) return;
    haptic("tick");
    window.scrollTo(0, 0);
    lastY = 0;
    var nav = $(".cino-m-nav--floating");
    if (nav) nav.removeAttribute("data-minimized");
    onScroll();
  });

  // ---- On-screen keyboard ----
  // Chrome and Firefox resize the page with interactive-widget=resizes-content
  // in the viewport meta; Safari only shrinks the visual viewport.
  var tallest = window.innerHeight, across = window.innerWidth;
  function onKeyboard() {
    var vv = window.visualViewport;
    if (window.innerWidth !== across) { across = window.innerWidth; tallest = 0; }
    tallest = Math.max(tallest, window.innerHeight);
    var a = document.activeElement;
    var typing = !!a && a.matches("input:not([type=checkbox]):not([type=radio]):not([type=range]), textarea, [contenteditable=true]");
    // A pinch zoom also shrinks the visual viewport.
    var covered = vv && vv.scale < 1.05 ? Math.max(0, window.innerHeight - vv.height - vv.offsetTop) : 0;
    var up = typing && (covered > 120 || tallest - window.innerHeight > 120);
    document.body.toggleAttribute("data-cino-keyboard", up);
    document.documentElement.style.setProperty("--cino-m-keyboard", up ? Math.round(covered) + "px" : "0px");
  }
  if (window.visualViewport) window.visualViewport.addEventListener("resize", onKeyboard);
  window.addEventListener("resize", onKeyboard);
  document.addEventListener("focusout", function () { setTimeout(onKeyboard, 0); });

  // ---- Clicks: search button, layers, chips, rail toggle ----
  document.addEventListener("click", function (e) {
    var el = e.target.closest ? e.target : e.target.parentElement;
    if (swallow) { swallow = false; e.preventDefault(); e.stopPropagation(); return; }
    var pick = el.closest("[data-cino-select]");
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
    var opener = el.closest("[data-cino-sheet-open], [data-cino-page-open]");
    if (opener) {
      open(document.getElementById(opener.getAttribute("data-cino-sheet-open") || opener.getAttribute("data-cino-page-open")));
      return;
    }
    var closer = el.closest("[data-cino-sheet-close], [data-cino-page-close]");
    if (closer) { close(closer.closest("dialog"), closer.value); return; }
    // A tap on the scrim: the click lands on the dialog itself, outside its box.
    if (el.matches("dialog.cino-m-sheet[open]")) {
      var r = el.getBoundingClientRect();
      if (e.clientY < r.top || e.clientY > r.bottom || e.clientX < r.left || e.clientX > r.right) close(el);
      return;
    }
    var chip = el.closest(".cino-m-chip");
    if (chip) {
      var group = chip.closest(".cino-m-chips"), on = chip.getAttribute("aria-pressed") !== "true";
      if (group.hasAttribute("data-cino-single")) $$(".cino-m-chip", group).forEach(function (c) { c.setAttribute("aria-pressed", "false"); });
      chip.setAttribute("aria-pressed", on ? "true" : "false");
      haptic("tick");
      fire(group, "cino-chips", { chip: chip, on: on });
      return;
    }
    var toggle = el.closest(".cino-m-nav__toggle");
    if (toggle) {
      var folded = document.body.toggleAttribute("data-rail-collapsed");
      toggle.setAttribute("aria-expanded", folded ? "false" : "true");
    }
  }, true);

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
    if (drag.d > drag.h * 0.3) close(s);
    s.style.removeProperty("--cino-m-drag");
    drag = null;
  }
  document.addEventListener("pointerup", endDrag);
  document.addEventListener("pointercancel", endDrag);

  // ---- Swipe rows and long press ----
  // `swallow` drops the click that a finished swipe or long press sends.
  var row = null, hold = null, swallow = false, ARM = 80;
  function endHold() { if (hold) { clearTimeout(hold.timer); hold = null; } }
  document.addEventListener("pointerdown", function (e) {
    swallow = false;
    if (!e.target.closest || e.button) return;
    var held = e.target.closest("[data-cino-hold]");
    if (held && e.pointerType !== "mouse") {
      hold = { x: e.clientX, y: e.clientY, timer: setTimeout(function () {
        hold = null;
        row = null;
        swallow = true;
        haptic("hold");
        fire(held, "cino-hold");
      }, 500) };
    }
    var r = e.target.closest(".cino-m-swipe");
    if (r && e.pointerType !== "mouse") row = { el: r, id: e.pointerId, x: e.clientX, y: e.clientY, dx: 0, on: false };
  });
  document.addEventListener("pointermove", function (e) {
    if (hold && Math.hypot(e.clientX - hold.x, e.clientY - hold.y) > 10) endHold();
    if (!row || e.pointerId !== row.id) return;
    var dx = e.clientX - row.x;
    if (!row.on) {
      if (Math.abs(dx) < 10 || Math.abs(dx) < Math.abs(e.clientY - row.y)) return;
      row.on = true;
      row.el.setPointerCapture(e.pointerId);
      row.el.setAttribute("data-swiping", "");
    }
    if (!$(dx > 0 ? ".cino-m-swipe__lead" : ".cino-m-swipe__trail", row.el)) dx = 0;
    row.dx = dx;
    row.el.style.setProperty("--cino-m-dx", dx + "px");
    row.el.setAttribute("data-side", dx > 0 ? "lead" : "trail");
    var armed = Math.abs(dx) >= ARM;
    if (armed !== row.el.hasAttribute("data-armed")) {
      row.el.toggleAttribute("data-armed", armed);
      if (armed) haptic("tick");
    }
  });
  function endRow(e) {
    endHold();
    if (!row) return;
    var r = row;
    row = null;
    if (!r.on) return;
    swallow = e.type === "pointerup";
    // The click, if any, comes right after; nothing later is dropped.
    setTimeout(function () { swallow = false; }, 50);
    r.el.removeAttribute("data-swiping");
    r.el.removeAttribute("data-armed");
    r.el.style.removeProperty("--cino-m-dx");
    if (e.type === "pointerup" && Math.abs(r.dx) >= ARM) fire(r.el, "cino-swipe", { side: r.dx > 0 ? "lead" : "trail" });
  }
  document.addEventListener("pointerup", endRow);
  document.addEventListener("pointercancel", endRow);
  // Right click and the menu key do what a long press does.
  document.addEventListener("contextmenu", function (e) {
    var held = e.target.closest && e.target.closest("[data-cino-hold]");
    if (!held) return;
    e.preventDefault();
    if (e.pointerType !== "touch" && e.pointerType !== "pen") fire(held, "cino-hold");
  });

  // ---- Swipe between tabs, pull to refresh ----
  var touch = null, pull = null;
  document.addEventListener("touchstart", function (e) {
    touch = pull = null;
    if (e.touches.length !== 1 || !e.target.closest(".cino-m-main")) return;
    var at = { x: e.touches[0].clientX, y: e.touches[0].clientY };
    var page = e.target.closest("[data-cino-refresh]");
    if (page && window.scrollY <= 0 && !page.hasAttribute("aria-busy") && !e.target.closest("dialog")) pull = { page: page, x: at.x, y: at.y, on: false, amount: 0 };
    if (e.target.closest("input, textarea, select, dialog, .cino-m-swipe, .cino-m-chips, [data-cino-no-swipe]")) return;
    touch = at;
  }, { passive: true });
  function mark(page) {
    var m = $(".cino-m-refresh", page);
    if (!m) {
      m = document.createElement("div");
      m.className = "cino-m-refresh";
      m.setAttribute("aria-hidden", "true");
      page.appendChild(m);
    }
    return m;
  }
  document.addEventListener("touchmove", function (e) {
    if (!pull) return;
    var dy = e.touches[0].clientY - pull.y, dx = Math.abs(e.touches[0].clientX - pull.x);
    if (!pull.on && (dy < 10 || dx > dy)) { if (dy < -10 || dx > 10) pull = null; return; }
    pull.on = true;
    endHold();
    var was = pull.amount;
    pull.amount = Math.max(0, Math.min(1.4, dy / 128));
    if (was < 1 && pull.amount >= 1) haptic("tick");
    mark(pull.page).style.setProperty("--cino-m-pull", pull.amount);
  }, { passive: true });
  function endPull() {
    if (!pull) return;
    var p = pull;
    pull = null;
    if (!p.on) return;
    var m = mark(p.page);
    m.style.removeProperty("--cino-m-pull");
    if (p.amount < 1) return;
    m.setAttribute("data-busy", "");
    p.page.setAttribute("aria-busy", "true");
    fire(p.page, "cino-refresh", { done: function () {
      m.removeAttribute("data-busy");
      p.page.removeAttribute("aria-busy");
    } });
  }
  document.addEventListener("touchcancel", function () { touch = null; if (pull) { pull.amount = 0; endPull(); } }, { passive: true });
  document.addEventListener("touchend", function (e) {
    endPull();
    if (!touch) return;
    var p = e.changedTouches[0], dx = p.clientX - touch.x, dy = p.clientY - touch.y;
    touch = null;
    if (window.innerWidth >= 600 || Math.abs(dx) < 64 || Math.abs(dx) < 2 * Math.abs(dy)) return;
    var tabs = $$(".cino-m-nav [role=tab]");
    var i = tabs.findIndex(function (b) { return b.getAttribute("aria-selected") === "true"; });
    var j = dx < 0 ? i + 1 : i - 1;
    if (i >= 0 && j >= 0 && j < tabs.length) tabs[j].click();
  }, { passive: true });

  // ---- Search: past searches while the field is empty ----
  function pastOf(d) { return "cino-search-" + d.getAttribute("data-cino-history"); }
  function remember(d, text) {
    text = text.trim();
    if (!text || !d.hasAttribute("data-cino-history")) return;
    var list = (store(pastOf(d)) || []).filter(function (h) { return h !== text; });
    store(pastOf(d), [text].concat(list).slice(0, 8));
  }
  function showPast(d) {
    var box = $(".cino-m-search__history", d), field = $('input[type="search"]', d);
    if (!box) return;
    var list = d.hasAttribute("data-cino-history") ? store(pastOf(d)) || [] : [];
    box.hidden = field.value !== "" || !list.length;
    var ul = $("ul", box);
    ul.textContent = "";
    list.forEach(function (h) {
      var li = document.createElement("li"), use = document.createElement("button"), del = document.createElement("button");
      use.type = del.type = "button";
      use.className = "cino-m-row";
      use.textContent = h;
      use.addEventListener("click", function () {
        field.value = h;
        field.dispatchEvent(new Event("input", { bubbles: true }));
        field.focus();
      });
      del.className = "cino-icon-btn";
      del.setAttribute("aria-label", t("Xoá khỏi lịch sử: ", "Remove from history: ") + h);
      del.textContent = "\u00d7";
      del.addEventListener("click", function () {
        store(pastOf(d), (store(pastOf(d)) || []).filter(function (x) { return x !== h; }));
        showPast(d);
        field.focus();
      });
      li.append(use, del);
      ul.appendChild(li);
    });
  }
  function startSearch(d) {
    var field = $('input[type="search"]', d);
    showPast(d);
    field.focus();
    if (d.cinoReady) return;
    d.cinoReady = true;
    field.addEventListener("input", function () { showPast(d); });
    field.addEventListener("change", function () { remember(d, field.value); });
  }

  // ---- Introduction ----
  function startIntro(d) {
    var track = $(".cino-m-intro__track", d), pages = $$(".cino-m-intro__page", d);
    var dots = $(".cino-m-dots", d), next = $("[data-cino-next]", d), skip = $(".cino-m-intro__skip", d);
    function at() { return Math.round(track.scrollLeft / Math.max(1, track.clientWidth)); }
    function go(i) { track.scrollTo({ left: i * track.clientWidth, behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" }); show(i); }
    function show(i) {
      var end = i >= pages.length - 1;
      $$("span", dots).forEach(function (s, k) { s.toggleAttribute("data-on", k === i); });
      dots.setAttribute("aria-label", t("Trang ", "Page ") + (i + 1) + "/" + pages.length);
      pages.forEach(function (p, k) { p.inert = k !== i; });
      next.textContent = end ? d.getAttribute("data-cino-start") || t("Bắt đầu", "Get started") : t("Tiếp", "Next");
      if (skip) skip.hidden = end;
      d.cinoPage = i;
    }
    if (!d.cinoReady) {
      d.cinoReady = true;
      dots.setAttribute("role", "img");
      pages.forEach(function () { dots.appendChild(document.createElement("span")); });
      var settle;
      track.addEventListener("scroll", function () { clearTimeout(settle); settle = setTimeout(function () { show(at()); }, 80); }, { passive: true });
      next.addEventListener("click", function () { if (d.cinoPage >= pages.length - 1) close(d, "done"); else { haptic("tick"); go(d.cinoPage + 1); } });
      d.addEventListener("keydown", function (e) {
        if (e.key === "ArrowRight" && d.cinoPage < pages.length - 1) go(d.cinoPage + 1);
        if (e.key === "ArrowLeft" && d.cinoPage > 0) go(d.cinoPage - 1);
      });
      d.cinoBack = function () {
        if (d.cinoPage < 1) return false;
        go(d.cinoPage - 1);
        return true;
      };
      d.addEventListener("close", function () { if (d.dataset.cinoOnce) store("cino-seen-" + d.dataset.cinoOnce, true); });
    }
    track.scrollLeft = 0;
    show(0);
    next.focus();
  }

  // ---- One-time code ----
  function startOtp(box) {
    var input = $("input", box), n = input.maxLength > 0 ? input.maxLength : 6;
    for (var i = 0; i < n; i++) {
      var cell = document.createElement("span");
      cell.setAttribute("aria-hidden", "true");
      box.appendChild(cell);
    }
    // Pasted codes come with spaces and dashes, which maxlength would count.
    input.removeAttribute("maxlength");
    var sent = "";
    function draw() {
      var code = input.value.replace(/\D/g, "").slice(0, n);
      if (code !== input.value) input.value = code;
      $$("span", box).forEach(function (s, k) {
        s.textContent = code[k] || "";
        s.toggleAttribute("data-here", k === Math.min(code.length, n - 1));
      });
      if (code.length === n && code !== sent) fire(box, "cino-otp", { code: code });
      sent = code;
    }
    input.addEventListener("input", function () { input.removeAttribute("aria-invalid"); draw(); });
    draw();
  }

  // ---- Snackbar ----
  var bar = null, barTimer = 0;
  function snackbar(o) {
    if (!bar) {
      bar = document.createElement("div");
      bar.className = "cino-m-snackbar";
      bar.setAttribute("role", "status");
      document.body.appendChild(bar);
      bar.addEventListener("pointerenter", function () { clearTimeout(barTimer); });
      bar.addEventListener("focusin", function () { clearTimeout(barTimer); });
      bar.addEventListener("pointerleave", function () { arm(3000); });
    }
    function hide() { bar.hidden = true; }
    function arm(ms) { clearTimeout(barTimer); barTimer = setTimeout(hide, ms); }
    bar.textContent = "";
    bar.hidden = false;
    var text = document.createElement("span");
    text.className = "cino-m-snackbar__text";
    text.textContent = o.text;
    bar.appendChild(text);
    if (o.action) {
      var b = document.createElement("button");
      b.type = "button";
      b.className = "cino-m-snackbar__action";
      b.textContent = o.action;
      b.addEventListener("click", function () { clearTimeout(barTimer); hide(); if (o.onAction) o.onAction(); });
      bar.appendChild(b);
    }
    arm(o.duration || 6000);
  }

  var api = window.CinoMobile = { open: open, close: close, snackbar: snackbar, haptic: haptic, haptics: true };

  document.addEventListener("DOMContentLoaded", function () {
    var toggle = $(".cino-m-nav__toggle");
    if (toggle) toggle.setAttribute("aria-expanded", document.body.hasAttribute("data-rail-collapsed") ? "false" : "true");
    $$(".cino-m-otp").forEach(startOtp);
    $$(".cino-m-intro[data-cino-once]").forEach(function (d) { if (!store("cino-seen-" + d.dataset.cinoOnce)) open(d); });
    onScroll();
    // A reload can keep entries of layers that are no longer open.
    later();
  });
})();
