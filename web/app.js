/* cino-ui web app layer, optional script (0.13.1). app.css works without it.
   - role="tablist": Left/Right (and Up/Down) move between the tabs, Home and
     End jump to the ends; the tab that takes focus is selected, and its
     aria-controls panel is shown (others hidden).
   - .cino-segmented with aria-pressed buttons: a click presses one and
     releases the others.
   - [data-cino-pane-toggle="<pane id>"] opens and closes a floating
     .cino-side-pane; Esc and .cino-side-pane__close close it and give the
     focus back to the toggle. */
(function () {
  // Tabs that are shown (a list can hide one, as mobile.css does with the
  // search tab while a floating bar shows its own search button).
  function allTabs(list) { return Array.prototype.slice.call(list.querySelectorAll('[role="tab"]')); }
  function tabs(list) {
    return allTabs(list).filter(function (t) {
      return t.getClientRects().length > 0 || t.getAttribute("aria-selected") === "true";
    });
  }
  function select(tab) {
    var list = tab.closest('[role="tablist"]');
    allTabs(list).forEach(function (t) {
      var on = t === tab;
      t.setAttribute("aria-selected", on ? "true" : "false");
      t.tabIndex = on ? 0 : -1;
      var id = t.getAttribute("aria-controls");
      var panel = id && document.getElementById(id);
      if (panel) panel.hidden = !on;
    });
    list.dispatchEvent(new CustomEvent("cino-tab", { detail: tab, bubbles: true }));
  }
  document.addEventListener("keydown", function (e) {
    var tab = e.target.closest && e.target.closest('[role="tab"]');
    if (tab) {
      var all = tabs(tab.closest('[role="tablist"]'));
      var i = all.indexOf(tab), n = all.length, j = -1;
      if (e.key === "ArrowRight" || e.key === "ArrowDown") j = (i + 1) % n;
      else if (e.key === "ArrowLeft" || e.key === "ArrowUp") j = (i - 1 + n) % n;
      else if (e.key === "Home") j = 0;
      else if (e.key === "End") j = n - 1;
      if (j >= 0) { e.preventDefault(); all[j].focus(); select(all[j]); }
      return;
    }
    if (e.key === "Escape") {
      var open = document.querySelector(".cino-side-pane[data-open]");
      if (open) closePane(open);
    }
  });
  function opener(pane) { return document.querySelector('[data-cino-pane-toggle="' + pane.id + '"]'); }
  function closePane(pane) {
    pane.removeAttribute("data-open");
    var t = opener(pane);
    if (t) { t.setAttribute("aria-expanded", "false"); t.focus(); }
  }
  document.addEventListener("click", function (e) {
    var t = e.target.closest && e.target.closest('[role="tab"]');
    if (t) { select(t); return; }
    var seg = e.target.closest && e.target.closest(".cino-segmented > [aria-pressed]");
    if (seg) {
      Array.prototype.forEach.call(seg.parentNode.querySelectorAll("[aria-pressed]"), function (b) {
        b.setAttribute("aria-pressed", b === seg ? "true" : "false");
      });
      return;
    }
    var toggle = e.target.closest && e.target.closest("[data-cino-pane-toggle]");
    if (toggle) {
      var pane = document.getElementById(toggle.getAttribute("data-cino-pane-toggle"));
      if (!pane) return;
      if (pane.hasAttribute("data-open")) closePane(pane);
      else {
        pane.setAttribute("data-open", "");
        toggle.setAttribute("aria-expanded", "true");
        var first = pane.querySelector("button, input, select, textarea, [tabindex]");
        if (first) first.focus();
      }
      return;
    }
    var close = e.target.closest && e.target.closest(".cino-side-pane__close");
    if (close) closePane(close.closest(".cino-side-pane"));
  });
  document.addEventListener("DOMContentLoaded", function () {
    Array.prototype.forEach.call(document.querySelectorAll('[role="tablist"]'), function (list) {
      var cur = list.querySelector('[role="tab"][aria-selected="true"]') || list.querySelector('[role="tab"]');
      if (cur) select(cur);
    });
  });
})();
