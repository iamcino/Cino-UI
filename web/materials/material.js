/* cino-ui web: the materials under a hand (optional, see material.css). Load it with `defer`.

   - Every button and piece answers a touch the way its material does.
   - Glass: a drop swells where a choice was, runs to the new one and sinks into it, and what
     lies under it is really bent (Chromium; other browsers show its rim). It follows tabs and
     .cino-segmented by itself; data-cino-glide-to names the part of a large tab it sinks into,
     data-cino-glide="off" on the list keeps it away. On keys inside [data-cino-drop] it rises while one is held.
   - Cinder: a hand that rests leaves one dim, even warmth, which follows slowly and cools.
   - <button data-cino-set-material="glass"> chooses a material, sets aria-pressed and keeps the
     choice for the next visit. An empty value takes the material off. To have it before the
     first paint, put this line in <head>, after the stylesheets:
       <script>try{const m=localStorage.getItem("cino-material");if(m!=null)document.documentElement.dataset.cinoMaterial=m}catch{}</script>

   API: CinoMaterial.get() -> "glass" or "", CinoMaterial.set("ink"), CinoMaterial.onChange(fn),
   CinoMaterial.glide(from, to) for a choice of your own, from element to element.
   Nothing moves when the system asks for less motion, and nothing runs while the page is at rest. */
(() => {
  const KEY = "cino-material";
  const PIECES = ".cino-piece-off, .cino-piece-key, .cino-button, .cino-btn, .cino-icon-button, .cino-icon-btn, .cino-segmented > button, .cino-m-nav__item, .cino-m-nav__search, .cino-m-fab, .cino-m-chip, .cino-m-card, .cino-m-menu__item";
  // The part of a tab in the bar of a phone that is the key.
  const face = (e) => e.querySelector("[data-cino-glide-to], .cino-m-nav__pill") || e;
  const WARM = `${PIECES}, .cino-piece-card, .cino-piece-well, .cino-card, .cino-group, .cino-input, .cino-m-list, .cino-m-stat`;
  const CHOICES = '[role="tab"], .cino-segmented > button';
  const DROP = { width: 132, height: 74 };
  const root = document.documentElement;
  const still = matchMedia("(prefers-reduced-motion: reduce)");
  const listeners = [];
  let drop, warmth;

  const get = () => root.dataset.cinoMaterial || "";

  function mark() {
    for (const b of document.querySelectorAll("[data-cino-set-material]")) {
      b.setAttribute("aria-pressed", String(b.dataset.cinoSetMaterial === get()));
    }
  }

  function set(name) {
    if (name) root.dataset.cinoMaterial = name;
    else delete root.dataset.cinoMaterial;
    try { localStorage.setItem(KEY, name || ""); } catch { /* private window */ }
    warmth?.removeAttribute("data-on");
    mark();
    for (const fn of listeners) fn(get());
  }

  // Ink soaks and lacquer wears with a ragged edge; the drop of glass bends through a map of its own shape.
  function filters() {
    if (document.getElementById("cino-ink")) return;
    const box = `x="0" y="0" width="${DROP.width}" height="${DROP.height}"`;
    const move = (from, map, scale) => `<feDisplacementMap in="SourceGraphic" ${map ? `in2="${map}"` : ""} scale="${scale}" xChannelSelector="R" yChannelSelector="G" ${from ? `result="${from}"` : ""}/>`;
    const ragged = (id, margin, noise, scale) =>
      `<filter id="${id}" x="-${margin}%" y="-${margin}%" width="${100 + 2 * margin}%" height="${100 + 2 * margin}%"><feTurbulence type="fractalNoise" ${noise}/>${move("", "", scale)}</filter>`;
    // Red, green and blue part by a hair, as they do in real glass.
    const colour = (name, row, scale) => {
      const rows = ["0 0 0 0 0", "0 0 0 0 0", "0 0 0 0 0", "0 0 0 1 0"];
      rows[row] = ["1 0 0 0 0", "0 1 0 0 0", "0 0 1 0 0"][row];
      return `${move(`bent-${name}`, "map", scale)}<feColorMatrix in="bent-${name}" values="${rows.join(" ")}" result="${name}"/>`;
    };
    const holder = document.createElement("div");
    holder.innerHTML = `<svg width="0" height="0" aria-hidden="true">
      ${ragged("cino-ink", 20, 'baseFrequency=".035" numOctaves="3" seed="4"', 46)}
      ${ragged("cino-rub", 10, 'baseFrequency=".09" numOctaves="3" seed="8"', 13)}
      <filter id="cino-lens" ${box} filterUnits="userSpaceOnUse" color-interpolation-filters="sRGB">
        <feImage ${box} href="${lens()}" preserveAspectRatio="none" result="map"/>
        ${colour("red", 0, 47.6)}${colour("green", 1, 47)}${colour("blue", 2, 46.4)}
        <feBlend in="red" in2="green" mode="screen" result="two"/><feBlend in="two" in2="blue" mode="screen"/>
        <feGaussianBlur stdDeviation=".45"/>
      </filter></svg>`;
    // Not as an attribute: a page whose Content-Security-Policy refuses inline styles would grow by a line.
    holder.firstElementChild.style.position = "absolute";
    document.body.append(holder.firstElementChild);
  }

  // Where each point of the drop takes its light from: a little larger in the middle, far away at the rim.
  function lens() {
    const { width, height } = DROP;
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext("2d");
    const map = context.createImageData(width, height);
    const radius = height / 2;
    for (let j = 0; j < height; j++) {
      for (let i = 0; i < width; i++) {
        const x = i + 0.5 - width / 2;
        const y = j + 0.5 - radius;
        const side = Math.sign(x) * Math.max(Math.abs(x) - (width / 2 - radius), 0);
        const far = Math.hypot(side, y) || 1;
        const inside = far < radius ? 1 : 0;
        const rim = 0.34 * Math.max(0, Math.min(1, 1 + (far - radius) / 22)) ** 3;
        const at = (j * width + i) * 4;
        map.data[at] = 128 - 127 * inside * ((rim * side) / far + (0.52 * x) / (width / 2));
        map.data[at + 1] = 128 - 127 * inside * ((rim * y) / far + (0.34 * y) / radius);
        map.data[at + 2] = 128;
        map.data[at + 3] = 255;
      }
    }
    context.putImageData(map, 0, 0);
    return canvas.toDataURL();
  }

  function part(name) {
    filters();
    const e = document.createElement("div");
    e.className = name;
    e.setAttribute("aria-hidden", "true");
    document.body.append(e);
    return e;
  }

  // ---- Glass -------------------------------------------------------------
  const place = ([x, y], scale = "1") => `translate(${x - DROP.width / 2}px, ${y - DROP.height / 2}px) scale(${scale})`;
  const middle = (e) => {
    const r = e.getBoundingClientRect();
    return [r.left + r.width / 2, r.top + r.height / 2];
  };
  let held = null;

  function clear() {
    held = null;
    drop ??= part("cino-drop");
    for (const a of drop.getAnimations()) a.cancel();
  }

  function glide(from, to) {
    if (get() !== "glass" || still.matches || !from || !to || from === to) return;
    clear();
    const [a, b] = [from, to].map((e) => middle(face(e)));
    const between = (t, up = 0) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t + up];
    const way = Math.hypot(b[0] - a[0], b[1] - a[1]);
    const far = Math.min(1, way / 500);
    const [long, thin] = Math.abs(b[0] - a[0]) >= Math.abs(b[1] - a[1]) ? [1 + 0.34 * far, 1 - 0.12 * far] : [1 - 0.12 * far, 1 + 0.34 * far];
    drop.animate(
      [
        { transform: place(between(0, 16), "0.3, 0.1"), opacity: 0 },
        { transform: place(between(0.04), "1.04, 1"), opacity: 1, offset: 0.2 },
        { transform: place(between(0.55, -1), `${long}, ${thin}`), opacity: 1, offset: 0.48 },
        { transform: place(between(1.012), "0.97, 1.05"), opacity: 1, offset: 0.72 },
        { transform: place(b), opacity: 1, offset: 0.82 },
        { transform: place(between(1, 17), "0.36, 0.12"), opacity: 1, offset: 0.97 },
        { transform: place(between(1, 18), "0.34, 0.08"), opacity: 0 },
      ],
      { duration: 620 + 220 * far, easing: "cubic-bezier(0.35, 0.1, 0.25, 1)" },
    );
  }

  function hold(key) {
    clear();
    const at = middle(key);
    const rise = drop.animate(
      [{ transform: place(at, "0.35"), opacity: 0 }, { transform: place(at), opacity: 1 }],
      { duration: 130, easing: "cubic-bezier(0.12, 0.62, 0.32, 1)", fill: "forwards" },
    );
    held = { rise, at };
  }

  function release() {
    if (!held) return;
    const { rise, at } = held;
    held = null;
    rise.finished.then(() => {
      rise.cancel();
      drop.animate(
        [
          { transform: place(at), opacity: 1 },
          { transform: place(at, "1.06, 0.94"), opacity: 0.9, offset: 0.35 },
          { transform: place(at, "0.6, 0.5"), opacity: 0 },
        ],
        { duration: 240, easing: "ease-in" },
      );
    }, () => { /* another drop has taken over */ });
  }

  // ---- Cinder ------------------------------------------------------------
  let cooling = 0;
  let warmed = null;
  function rest(e) {
    if (get() !== "cinder" || still.matches) return;
    const on = e.target.closest?.(WARM);
    if (!on && !warmth) return;
    warmth ??= part("cino-warmth");
    if (on) {
      const r = on.getBoundingClientRect();
      const at = `${e.clientX - r.left - 170}px ${e.clientY - r.top - 170}px`;
      Object.assign(warmth.style, { left: `${r.left}px`, top: `${r.top}px`, width: `${r.width}px`, height: `${r.height}px`, backgroundPosition: at });
      if (on !== warmed) {  // from one piece to the next it does not travel over what lies between
        warmed = on;
        warmth.style.borderRadius = getComputedStyle(on).borderRadius;
        for (const a of warmth.getAnimations()) if (a.transitionProperty?.startsWith("background-position")) a.finish();
      }
    }
    warmth.toggleAttribute("data-on", Boolean(on));
    clearTimeout(cooling);
    cooling = setTimeout(() => warmth.removeAttribute("data-on"), e.pointerType === "mouse" ? 1600 : 260);
  }

  // ---- Any material ------------------------------------------------------
  function touch(piece, e) {
    filters();
    const r = piece.getBoundingClientRect();
    const answer = document.createElement("span");
    const inside = (v, size) => `${Math.min(Math.max(v, 0), size)}px`;
    answer.className = "cino-touch";
    answer.setAttribute("aria-hidden", "true");
    answer.style.setProperty("--x", inside(e.clientX - r.left, r.width));
    answer.style.setProperty("--y", inside(e.clientY - r.top, r.height));
    answer.style.setProperty("--d", `${Math.max(r.width, r.height) * 2.1}px`);
    const spot = document.createElement("i");
    spot.onanimationend = () => answer.remove();
    answer.append(spot);
    piece.append(answer);
  }

  let before = null; // the choice that a press is about to leave
  addEventListener("pointerdown", (e) => {
    rest(e);
    if (!get() || still.matches || !e.target.closest) return;
    const choice = e.target.closest(CHOICES);
    before = choice && choice.parentElement.querySelector('[aria-selected="true"], [aria-pressed="true"]');
    const piece = e.target.closest(PIECES);
    if (!piece || piece.disabled || piece.getAttribute("aria-disabled") === "true") return;
    touch(piece.matches(".cino-m-nav__item") ? face(piece) : piece, e);
    if (get() === "glass" && piece.closest("[data-cino-drop]")) hold(piece);
  });
  addEventListener("pointermove", rest, { passive: true });
  // A piece that went away with its page takes its warmth along.
  addEventListener("click", () => requestAnimationFrame(() => {
    if (warmed && !warmed.getClientRects().length) warmth.style.width = "0";
  }));
  addEventListener("scroll", () => warmth?.removeAttribute("data-on"), { passive: true, capture: true });
  for (const name of ["pointerup", "pointercancel", "blur"]) addEventListener(name, release);

  document.addEventListener("click", (e) => {
    const b = e.target.closest?.("[data-cino-set-material]");
    if (b) set(b.dataset.cinoSetMaterial);
    const choice = e.target.closest?.(CHOICES);
    if (choice && before?.isConnected && !choice.closest('[data-cino-glide="off"]')) glide(before, choice);
    before = null;
  });

  try {
    const kept = localStorage.getItem(KEY);
    if (kept !== null && kept !== get()) set(kept);
  } catch { /* private window */ }
  mark();
  window.CinoMaterial = { get, set, glide, onChange: (fn) => listeners.push(fn) };
})();
