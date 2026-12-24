// Slides of the kit: keys, swipes, the camera, and a second window for the speaker.
// Used by tools/deck.py. Stores and sends nothing.
{
  const root = document.documentElement, stage = document.getElementById("stage"), tools = document.getElementById("tools");
  const slides = [...document.querySelectorAll(".slide")], vi = root.lang === "vi";
  const word = {
    back: vi ? "Lùi" : "Back", next: vi ? "Tiếp" : "Next", notes: vi ? "Người nói" : "Speaker", full: vi ? "Toàn màn hình" : "Full screen",
    then: vi ? "Tiếp theo: " : "Next: ", last: vi ? "Đây là slide cuối." : "This is the last slide.", none: vi ? "Slide này không có ghi chú." : "No notes for this slide.",
  };
  const speaking = location.hash === "#speaker" && window.opener;
  let at = 0, other = speaking ? window.opener : null, started = 0;

  const button = (name, run) => {
    const b = document.createElement("button");
    b.type = "button"; b.textContent = word[name]; b.onclick = run;
    tools.append(b);
    return b;
  };
  const back = button("back", () => go(at - 1)), place = document.createElement("span"), next = button("next", () => go(at + 1));
  tools.insertBefore(place, next);
  if (!speaking) {
    button("notes", speaker);
    if (document.fullscreenEnabled) button("full", full);
  }

  function show(n) {
    at = Math.max(0, Math.min(slides.length - 1, n));
    stage.style.setProperty("--camera", slides[at].style.getPropertyValue("--camera"));
    slides.forEach((s, i) => { s.classList.toggle("on", i === at); s.inert = i !== at; });
    place.textContent = `${at + 1} / ${slides.length}`;
    back.disabled = at === 0; next.disabled = at === slides.length - 1;
    if (!speaking) {
      // A page made of a srcdoc or a blob may refuse this; the talk goes on without it.
      try { history.replaceState(null, "", `#${at + 1}`); } catch { /* no address to keep */ }
      return;
    }
    const then = slides[at + 1]?.querySelector("h1, h2");
    document.querySelector("#speaker p").textContent = slides[at].querySelector(".notes")?.textContent || word.none;
    document.querySelector("#speaker .then").textContent = then ? word.then + then.textContent : word.last;
  }
  function go(n) {
    show(n);
    // The number of a slide is all that goes from one window to the other.
    other?.postMessage({ deck: at }, "*");
  }
  function full() {
    if (document.fullscreenElement) document.exitFullscreen(); else root.requestFullscreen().catch(() => {});
  }
  function speaker() {
    other = window.open(location.href.split("#")[0] + "#speaker", "speaker", "width=1100,height=620");
  }
  function fit() {
    const w = speaking ? innerWidth * 0.55 : innerWidth, k = Math.min(w / 960, innerHeight / 540);
    stage.style.transform = `translate(${(w - 960 * k) / 2}px, ${speaking ? 20 : (innerHeight - 540 * k) / 2}px) scale(${k})`;
  }

  addEventListener("message", e => {
    if (!other || e.source !== other || !e.data) return;
    if (e.data.deck === "hello") other.postMessage({ deck: at }, "*");
    else if (Number.isInteger(e.data.deck)) show(e.data.deck);
  });
  addEventListener("keydown", e => {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.target.closest?.("button") && (e.key === " " || e.key === "Enter")) return;
    const step = { ArrowRight: 1, ArrowDown: 1, PageDown: 1, " ": 1, Enter: 1, ArrowLeft: -1, ArrowUp: -1, PageUp: -1, Backspace: -1 }[e.key];
    if (step) go(at + step);
    else if (e.key === "Home") go(0);
    else if (e.key === "End") go(slides.length - 1);
    else if (e.key.toLowerCase() === "f" && !speaking) full();
    else if (e.key.toLowerCase() === "s" && !speaking) speaker();
    else return;
    e.preventDefault();
  });
  let from = null, hide = 0;
  stage.addEventListener("pointerdown", e => { from = e.clientX; });
  addEventListener("pointerup", e => {
    if (from === null) return;
    const moved = e.clientX - from;
    from = null;
    if (Math.abs(moved) > 40) go(at + (moved < 0 ? 1 : -1));
  });
  const wake = () => { tools.classList.add("show"); clearTimeout(hide); hide = setTimeout(() => tools.classList.remove("show"), 2500); };
  addEventListener("pointermove", wake);
  addEventListener("pointerdown", wake);
  addEventListener("resize", fit);
  addEventListener("hashchange", () => { const n = parseInt(location.hash.slice(1), 10); if (n && n - 1 !== at) go(n - 1); });

  if (speaking) {
    root.classList.add("speaking");
    const clock = document.querySelector("#speaker time");
    started = Date.now();
    setInterval(() => { const s = Math.floor((Date.now() - started) / 1000); clock.textContent = `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`; }, 250);
    other.postMessage({ deck: "hello" }, "*");
  }
  fit();
  show((parseInt(location.hash.slice(1), 10) || 1) - 1);
}
