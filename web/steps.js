/* cino-ui web: moves a list of steps (optional, see steps.css). Load it with `defer`.

   <ol class="cino-steps" id="update">
     <li data-done="48 MB">Download</li>
     <li data-done="Matches the original" data-need="Waiting for the download">Check</li>
     ...
   </ol>

   CinoSteps.set(ol, { current: 1, progress: 0.42, note: "42%", fault: false })
     current    the step that leads, from 0; the number of steps when all are done
     progress   0 to 1 of that step
     note       what it says now, for example how far it is
     fault      it went wrong here: the step stays, and so does its progress
     quiet      true for a set that a screen reader should not hear
   Call it as often as the progress changes: only what is new is written.

   data-done is the result a finished step shows, data-need the reason a later one is locked.
   A list with cino-steps--compact takes the same call. */
(function () {
  "use strict";
  const vi = !/^en/i.test(document.documentElement.lang);
  const WORDS = vi
    ? { step: "Bước", of: "trên", next: "Kế tiếp", all: "Đã xong tất cả", resting: "đã xong", leading: "đang ở bước này", fault: "bị lỗi", held: "đang khóa", silent: "chưa tới" }
    : { step: "Step", of: "of", next: "Next", all: "All done", resting: "done", leading: "current", fault: "failed", held: "locked", silent: "not yet" };
  const ICON = {
    resting: '<path d="M4 10.5 8.2 14.7 16 6"/>',
    held: '<rect x="4.5" y="9" width="11" height="7.5" rx="1.8"/><path d="M7 9V6.6a3 3 0 0 1 6 0V9"/>',
    fault: '<path d="M10 4.5v7M10 15.4v.1"/>',
  };
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const lists = new WeakMap();

  function make(tag, name, inside) {
    const e = document.createElement(tag);
    e.className = name;
    e.append(...inside);
    return e;
  }
  function build(list) {
    const rows = [...list.children].map((li) => {
      const old = li.querySelector(".cino-step__name");
      const name = old || make("span", "cino-step__name", [li.textContent.trim()]);
      const note = li.querySelector(".cino-step__note") || make("span", "cino-step__note", []);
      const mark = make("span", "cino-step__mark", []);
      const line = make("i", "cino-step__line", []);
      line.setAttribute("aria-hidden", "true");
      mark.setAttribute("role", "img");
      li.classList.add("cino-step");
      li.replaceChildren(mark, line, make("span", "cino-step__text", [name, note]));
      return { li, mark, name, note, shape: "" };
    });
    const say = make("p", "cino-steps__say", []);
    say.setAttribute("role", "status");
    list.after(say);
    const made = { rows, say, current: null, fault: false };
    lists.set(list, made);
    return made;
  }
  const write = (e, text) => { if (e.textContent !== text) e.textContent = text; };

  // The step that finished hands over: the new one answers as its material answers a touch.
  function handOver(from, to) {
    if (still.matches || !window.CinoMaterial || !to.offsetWidth) return;
    if (CinoMaterial.get() === "glass") { if (from) CinoMaterial.glide(from, to); return; }
    const touch = make("span", "cino-touch", [document.createElement("i")]);
    touch.style.setProperty("--x", "0px");
    touch.style.setProperty("--y", "50%");
    touch.style.setProperty("--d", "96px");
    touch.firstChild.addEventListener("animationend", () => touch.remove());
    to.append(touch);
  }

  function set(list, { current = 0, progress = 0, note = "", fault = false, quiet = false } = {}) {
    const made = lists.get(list) || build(list);
    const { rows } = made;
    current = Math.min(Math.max(current, 0), rows.length);
    const moved = made.current !== current;
    rows.forEach(({ li, mark, name, note: words }, i) => {
      const at = i - current;
      const standing = at < 0 ? "resting" : ["leading", "next", "held"][at] || "silent";
      const failed = at === 0 && fault;
      const shape = failed ? "fault" : standing;
      if (rows[i].shape !== shape) {
        rows[i].shape = shape;
        li.dataset.standing = standing;
        li.toggleAttribute("data-fault", failed);
        if (at === 0) li.setAttribute("aria-current", "step"); else li.removeAttribute("aria-current");
        mark.className = "cino-step__mark" + (shape === "leading" ? " cino-piece-key" : shape === "next" || failed ? " cino-piece-off" : "");
        if (ICON[shape]) mark.innerHTML = `<svg viewBox="0 0 20 20" aria-hidden="true">${ICON[shape]}</svg>`; else mark.textContent = i + 1;
        mark.setAttribute("aria-label", `${WORDS.step} ${i + 1}, ${WORDS[shape === "next" ? "silent" : shape]}`);
      }
      if (at === 0) li.style.setProperty("--p", Math.min(Math.max(progress, 0), 1)); else li.style.removeProperty("--p");
      write(words, at === 0 ? note : at < 0 ? li.dataset.done || "" : at === 1 ? WORDS.next : at === 2 ? li.dataset.need || "" : "");
    });
    const lead = rows[current];
    if (moved && made.current !== null && lead) handOver(rows[current - 1]?.mark, lead.mark);
    if (!quiet && (moved ? made.current !== null : made.fault !== fault)) {
      write(made.say, lead ? `${WORDS.step} ${current + 1} ${WORDS.of} ${rows.length}${fault ? " " + WORDS.fault : ""}, ${lead.name.textContent}. ${note}` : WORDS.all);
    }
    made.current = current;
    made.fault = fault;
  }

  window.CinoSteps = { set };
})();
