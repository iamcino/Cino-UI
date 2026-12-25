/* cino-ui web: <cino-holder>, an amount as things in a vessel (optional). Each material keeps
   its own: a porcelain jar of rice, a crystal jar of sweets, a paper bag of coffee, a bottle of
   ink, a present full of biscuits, a lucky money envelope, a coal stove. Load it with `defer`,
   after the stylesheets of material.css.

     <button><cino-holder value="0.7"></cino-holder> <b>Food</b> 2.100.000 đ</button>

   value     how full it is, 0 to 1. Change it and the things fall in, or jump out.
   selected  the one being looked at. Coal glows then; the page decides what else it means.
   --cino-holder-scale  1 is 120 by 188 px, with room above for the lid.

   A picture is never the number: write the number beside it. Screen readers skip the holder
   unless it has an aria-label. Everything is drawn here, nothing is downloaded, and nothing
   runs once the things lie still. */
(() => {
  const HOLDERS = [
    {
      soft: 1,
      shape: [
        [0, 27],
        [9, 28],
        [18, 38],
        [36, 53],
        [62, 58],
        [100, 54],
        [150, 43],
        [176, 38],
        [188, 41],
      ],
      room: [40, 164, 6, 20],
      r: 0,
      grain: 1,
    },
    {
      soft: 1,
      shape: [
        [0, 38],
        [12, 38],
        [24, 50],
        [42, 54],
        [150, 50],
        [170, 47],
        [188, 51],
      ],
      room: [14, 166, 5, 30],
      r: 9.5,
    },
    {
      soft: 0,
      shape: [
        [0, 50],
        [188, 50],
      ],
      room: [24, 150, 8, 36],
      r: 5.2,
    },
    {
      soft: 0,
      shape: [
        [0, 22],
        [4, 20],
        [24, 20],
        ...Array.from({ length: 33 }, (_, i) => [28 + i * 5, 58 * Math.sqrt(1 - ((i * 5 - 84) / 92) ** 2)]),
      ],
      room: [24, 184, 4, 24],
      r: 0,
    },
    {
      soft: 0,
      shape: [
        [0, 53],
        [188, 53],
      ],
      room: [16, 176, 9, 34],
      r: 13,
    },
    {
      soft: 0,
      shape: [
        [0, 51],
        [188, 51],
      ],
      room: [0, 180, 6, 40],
      r: 0,
      notes: 12,
    },
    {
      soft: 0,
      shape: [
        [0, 46],
        [188, 46],
      ],
      room: [24, 140, 10, 30],
      r: 10,
    },
  ];
  const half = (k, y) => {
    const p = HOLDERS[k].shape;
    if (y <= 0) return p[0][1];
    for (let i = 1; i < p.length; i++)
      if (y <= p[i][0]) {
        let t = (y - p[i - 1][0]) / (p[i][0] - p[i - 1][0]);
        if (HOLDERS[k].soft) t = t * t * (3 - 2 * t);
        return p[i - 1][1] + (p[i][1] - p[i - 1][1]) * t;
      }
    return p.at(-1)[1];
  };
  const outline = (k, a, b, wall = 0) => {
    const l = [],
      r = [];
    for (let y = a; y < b; y += 2) {
      l.push([60 - half(k, y) + wall, y]);
      r.unshift([60 + half(k, y) - wall, y]);
    }
    r.unshift([60 + half(k, b) - wall, b]);
    l.push([60 - half(k, b) + wall, b]);
    if (wall) {
      const c = Math.min(9, wall + 3);
      const cut = (q, n) =>
        q.map(([x, y]) => {
          const d = Math.min(y - a, b - y);
          return d < c ? [x + n * (c - Math.sqrt(c * c - (c - d) * (c - d))), y] : [x, y];
        });
      return "M" + [...cut(l, 1), ...cut(r, -1)].map((p) => p.map((n) => n.toFixed(1))).join("L") + "Z";
    }
    return "M" + [...l, ...r].map((p) => p.map((n) => n.toFixed(1))).join("L") + "Z";
  };
  const room = (k) => outline(k, HOLDERS[k].room[0], HOLDERS[k].room[1], HOLDERS[k].room[2]);
  const svg = (s) =>
    `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="-20 -56 160 256">${s}</svg>`)}")`;
  const ramp = (id, stops, v) =>
    `<linearGradient id="${id}" ${v ? 'x2="0" y2="1"' : ""}>${stops.map(([o, c, a = 1]) => `<stop offset="${o}" stop-color="${c}" stop-opacity="${a}"/>`).join("")}</linearGradient>`;
  // Marks that go round the jar: close together at the sides, wide in the middle.
  const around = (k, y, n, f) => {
    let s = "";
    for (let i = 0; i < n; i++) {
      const a = ((i + 0.5) / n) * Math.PI - Math.PI / 2,
        b = Math.PI / n / 2,
        h = half(k, y);
      s += f(60 + h * Math.sin(a - b), 60 + h * Math.sin(a + b), y);
    }
    return s;
  };
  const ring = (k, y, c, w) => {
    const h = half(k, y);
    return `<path d="M${60 - h} ${y}Q60 ${y + 5} ${60 + h} ${y}" fill="none" stroke="${c}" stroke-width="${w}"/>`;
  };
  const ground = `<ellipse cx="62" cy="189" rx="54" ry="6" fill="#000" opacity=".2" filter="url(#b)"/>`,
    blur = `<filter id="b" x="-30%" y="-100%" width="160%" height="300%"><feGaussianBlur stdDeviation="3"/></filter>`;

  function vessel(k, dark) {
    const R = room(k),
      O = outline(k, 0, 188),
      wall = (fill, x = "") => `<path fill-rule="evenodd" d="${O}${R}" fill="${fill}" ${x}/>`;
    const gloss = (o = 0.7) =>
      `<path d="M${60 - half(k, 60) + 12} 46Q${60 - half(k, 60) + 8} 84 ${60 - half(k, 120) + 13} 128" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" opacity="${o}"/><path d="M${60 + half(k, 60) - 11} 60v52" stroke="#fff" stroke-width="2" stroke-linecap="round" opacity="${o * 0.6}"/>`;
    if (k == 0) {
      const w = dark ? ["#0c1d52", "#24469c", "#173379", "#081540"] : ["#c3d3ea", "#ffffff", "#f3f7fd", "#a9bddb"],
        c = dark ? "#dfe9ff" : "#1c4fb4",
        d =
          blur +
          ramp("w", [
            [0, w[0]],
            [0.28, w[1]],
            [0.62, w[2]],
            [1, w[3]],
          ]) +
          ramp("i", [
            [0, "#0b1f55"],
            [0.5, "#1d3d86"],
            [1, "#091a49"],
          ]);
      const petal = (y, h, n) =>
        around(k, y, n, (a, b) => {
          const m = (a + b) / 2;
          return `<path d="M${a + 0.6} ${y}C${a} ${y - h * 0.6} ${m - 1} ${y - h * 0.8} ${m} ${y - h}C${m + 1} ${y - h * 0.8} ${b} ${y - h * 0.6} ${b - 0.6} ${y}Z" fill="none" stroke="${c}" stroke-width="1.3"/><path d="M${m} ${y - h * 0.7}q${(b - a) * 0.26} ${h * 0.3} 0 ${h * 0.5}q${-(b - a) * 0.26} ${-h * 0.2} 0 ${-h * 0.5}Z" fill="${c}"/>`;
        });
      return {
        back: `<defs>${d}</defs>${ground}<path d="${O}" fill="url(#i)"/>`,
        front: `<defs>${d}<clipPath id="c"><path d="${O}"/></clipPath></defs>${wall("url(#w)")}<g clip-path="url(#c)"><path d="${R}" fill="none" stroke="${c}" stroke-width="1.6"/><path d="${R}" fill="none" stroke="#fff" stroke-width=".8" opacity=".6" transform="translate(-.9 -.9)"/>${ring(k, 12, c, 2)}${petal(33, 15, 9)}${ring(k, 35, c, 1)}${petal(183, 14, 9)}${ring(k, 167, c, 1.4)}${ring(k, 184, c, 2)}</g><path d="M30 21q-9 7-12 16" stroke="#fff" stroke-width="4" fill="none" stroke-linecap="round" opacity=".8"/>`,
        lid: `<defs>${d}</defs><path d="M29 4C28-14 42-25 60-25S92-14 91 4Q60 11 29 4Z" fill="url(#w)"/><circle cx="60" cy="-29" r="7" fill="url(#w)"/><circle cx="60" cy="-29" r="3" fill="${c}"/><path d="M30-1Q60 6 90-1" fill="none" stroke="${c}" stroke-width="2"/>${[-24, -12, 0, 12, 24].map((x) => `<path d="M${60 + x} 0q-5-8 ${-x * 0.2}-16q5 8 ${x * 0.2} 16" fill="none" stroke="${c}" stroke-width="1.3"/>`).join("")}<path d="M40-8q3-9 11-12" stroke="#fff" stroke-width="3" fill="none" stroke-linecap="round" opacity=".85"/>`,
      };
    }
    if (k == 1) {
      const e = dark ? "#a9c4ff" : "#5c7fd0",
        f = dark ? 0.14 : 0.42,
        d =
          blur +
          ramp("g", [
            [0, e, 0.7],
            [0.05, "#fff", 0.85],
            [0.13, e, 0.42],
            [0.26, "#fff", 0.06],
            [0.76, "#fff", 0.06],
            [0.88, e, 0.4],
            [0.95, "#fff", 0.8],
            [1, e, 0.75],
          ]) +
          ramp(
            "h",
            [
              [0, "#fff", 0.9],
              [0.5, e, 0.35],
              [1, "#fff", 0.8],
            ],
            1,
          );
      const cut = (y, h, n) =>
        around(k, y, n, (a, b) => {
          const m = (a + b) / 2;
          return `<path d="M${m} ${y - h}L${b} ${y - h / 2}L${m} ${y}L${a} ${y - h / 2}Z" fill="${e}" fill-opacity=".42" stroke="#fff" stroke-opacity=".95" stroke-width=".9"/><path d="M${m} ${y}L${b} ${y - h / 2}H${m}Z" fill="${dark ? "#e4edff" : "#2f57b8"}" fill-opacity=".38"/><path d="M${m} ${y - h}L${b} ${y - h / 2}H${a}Z" fill="#fff" fill-opacity=".72"/>`;
        });
      return {
        back: `<defs>${d}</defs>${ground}<path d="${O}" fill="${dark ? "#c8d8ff" : "#ffffff"}" fill-opacity="${f}"/>`,
        front: `<defs>${d}</defs><path d="${O}" fill="url(#g)" stroke="${e}" stroke-opacity=".7" stroke-width="1.2"/>${wall("url(#h)", 'opacity=".5"')}${cut(187, 19, 9)}${cut(24, 13, 9)}${gloss(0.75)}`,
        lid: `<defs>${d}</defs><path d="M20 3L26-9L42-19H78L94-9L100 3Q60 10 20 3Z" fill="#fff" fill-opacity="${dark ? 0.35 : 0.6}" stroke="${e}" stroke-opacity=".8"/><path d="M20 3L26-9L42-19L36 6Z" fill="${e}" fill-opacity=".45"/><path d="M54-19L50 6H70L66-19Z" fill="#fff" fill-opacity=".55"/><path d="M100 3L94-9L78-19L84 6Z" fill="${e}" fill-opacity=".6"/><path d="M42-19L36 5M78-19L84 5M54-19L50 6M66-19L70 6M26-9H94" stroke="${e}" stroke-opacity=".55" fill="none"/><path d="M60-44L70-36L68-24L60-19L52-24L50-36Z" fill="#fff" fill-opacity=".7" stroke="${e}"/><path d="M60-44L56-32L60-19L64-32ZM50-36H70" fill="#fff" fill-opacity=".5" stroke="${e}" stroke-width=".8"/>`,
      };
    }
    if (k == 2) {
      const p = dark ? ["#6d4a2c", "#8a6240", "#573820"] : ["#d9b382", "#ecd0a4", "#c2965f"],
        t = dark ? "#ffe2b8" : "#7a2f16",
        d =
          blur +
          ramp("p", [
            [0, p[2]],
            [0.07, p[1]],
            [0.5, p[0]],
            [0.93, p[1]],
            [1, p[2]],
          ]) +
          `<filter id="n"><feTurbulence type="fractalNoise" baseFrequency=".03 .5" numOctaves="2" seed="4"/><feColorMatrix values="0 0 0 0 .3 0 0 0 0 .15 0 0 0 0 .05 0 0 0 .5 -.18"/><feComposite in2="SourceGraphic" operator="in"/></filter>`;
      return {
        back: `<defs>${d}</defs>${ground}<path d="${O}" fill="${dark ? "#1c100a" : "#3a2214"}"/>`,
        front: `<defs>${d}</defs>${wall("url(#p)")}${wall("#000", 'filter="url(#n)"')}<path d="${R}" fill="none" stroke="#3b1f0c" stroke-width="1.4" opacity=".55"/><path d="M12 188L24 158M108 188L96 158M10 4L20 22M110 4L100 22" stroke="#000" opacity=".16"/><path d="M12 188L24 158L25 188Z" fill="#fff" opacity=".14"/><path d="M108 188L96 158L95 188Z" fill="#000" opacity=".12"/>
        <g transform="translate(60 169)" fill="none" stroke="${t}" stroke-width="1.8" stroke-linecap="round"><ellipse rx="7.5" ry="11" transform="rotate(55)"/><path d="M-8 5Q-2 3 0 0T8-5"/><path d="M-30 0h12M18 0h12" /></g>`,
        lid: `<defs>${d}</defs><path d="M9 6V-20L12-23L15-20L18-23L21-20L24-23L27-20L30-23L33-20L36-23L39-20L42-23L45-20L48-23L51-20L54-23L57-20L60-23L63-20L66-23L69-20L72-23L75-20L78-23L81-20L84-23L87-20L90-23L93-20L96-23L99-20L102-23L105-20L108-23L111-20V6Z" fill="url(#p)"/><path d="M9 6H111V9Q60 13 9 9Z" fill="#000" opacity=".22"/><rect x="4" y="-10" width="112" height="9" rx="2" fill="${t}"/><rect x="4" y="-10" width="112" height="3" rx="1.5" fill="#fff" opacity=".25"/>`,
      };
    }
    if (k == 3) {
      const c = dark ? "#e6e3d8" : "#16181d",
        d = `<filter id="q" x="-10%" y="-10%" width="120%" height="120%"><feTurbulence type="fractalNoise" baseFrequency=".05 .03" numOctaves="2" seed="7"/><feDisplacementMap in="SourceGraphic" scale="4.5" xChannelSelector="R" yChannelSelector="G"/></filter><filter id="s"><feGaussianBlur stdDeviation="5"/></filter>`;
      const l = [],
        r = [];
      for (let y = 2; y <= 188; y += 4) {
        l.push([60 - half(k, y), y]);
        r.push([60 + half(k, y), y]);
      }
      const stroke = (q, w) => {
        const a = [],
          b = [];
        q.forEach(([x, y], i) => {
          const t = i / (q.length - 1),
            n = w * (0.35 + Math.sin(Math.PI * Math.min(1, t * 1.15)) * 0.9);
          a.push([x - n / 2, y]);
          b.unshift([x + n / 2, y]);
        });
        return "M" + [...a, ...b].map((p) => p.map((n) => n.toFixed(1))).join("L") + "Z";
      };
      return {
        back: `<defs>${d}</defs><path d="${O}" fill="${dark ? "#d9d5c8" : "#fbfaf5"}" opacity="${dark ? 1 : 0.82}"/><path d="M96 40Q112 90 98 150Q88 172 80 180Q100 110 96 40Z" fill="#16181d" opacity=".16" filter="url(#s)"/>`,
        front: `<defs>${d}</defs><g filter="url(#q)" fill="${c}"><path d="${stroke(l, 5)}"/><path d="${stroke(r, 3.8)}"/><path d="M37 1Q60 7 84 0Q86 3 83 5Q60 11 38 6Q34 4 37 1Z"/><path d="M41 23Q60 28 80 22Q80 25 60 28Q42 27 41 23Z" opacity=".7"/><path d="M27 187Q60 195 95 186Q90 182 60 184Q34 183 27 187Z"/></g>`,
        lid: `<defs>${d}</defs><path d="M44-12H76L73 9Q60 13 47 9Z" fill="${dark ? "#c9c4b4" : "#6b6e76"}"/><g filter="url(#q)" fill="${c}"><path d="M36-26Q60-32 85-26Q89-18 84-10Q60-5 36-10Q31-18 36-26Z"/></g>`,
      };
    }
    if (k == 4) {
      const knit = (id, a, b) =>
        `<pattern id="${id}" width="7" height="6" patternUnits="userSpaceOnUse"><rect width="7" height="6" fill="${a}"/><path d="M0 0L3.3 2.8V6L0 3.2ZM7 0L3.7 2.8V6L7 3.2Z" fill="${b}"/></pattern>`;
      const d =
        blur +
        (dark ? knit("k", "#7c1414", "#b32622") : knit("k", "#9d1a1a", "#d13530")) +
        knit("z", "#d6d0bd", "#fffdf4") +
        ramp("v", [
          [0, "#000", 0.3],
          [0.2, "#fff", 0.12],
          [0.6, "#000", 0],
          [1, "#000", 0.34],
        ]) +
        ramp("t", [
          [0, "#c9973a"],
          [0.35, "#ffe7a3"],
          [0.7, "#dcaa45"],
          [1, "#a97a22"],
        ]);
      const tree = (x, y) => `<path d="M${x} ${y}h7v-3h7v-3h7v-3h-3.5v-3h-3.5v-3h-3.5v3h-3.5v3h-3.5v3h-3.5z" fill="url(#z)"/>`;
      const loop = "M60-20C36-56 6-44 18-26C24-16 46-18 60-20Z",
        loop2 = "M60-20C84-56 114-44 102-26C96-16 74-18 60-20Z";
      return {
        back: `<defs>${d}</defs>${ground}<path d="${O}" fill="${dark ? "#0e2a23" : "#17443a"}"/>`,
        front: `<defs>${d}</defs>${wall("url(#k)")}<path d="M7 181H113" stroke="url(#z)" stroke-width="5" stroke-dasharray="7 7"/>${wall("url(#v)")}<path d="${R}" fill="none" stroke="url(#z)" stroke-width="2.4"/><path d="M55 4h10v184H55z" fill="url(#t)"/><path d="M55 4v184M65 4v184" stroke="#7a5414" stroke-width=".7" opacity=".6"/>`,
        lid: `<defs>${d}</defs><path d="M3-16H117V12H3Z" fill="url(#k)"/><path d="M3 7H117V13H3Z" fill="url(#z)"/><path d="M3-16H117V13H3Z" fill="url(#v)"/><path d="M54-16H66V13H54Z" fill="url(#t)"/><path d="M58-20L36 6L46 5L50 12L63-18ZM62-20L84 6L74 5L70 12L57-18Z" fill="#c08f35"/><path d="${loop}${loop2}" fill="url(#t)" stroke="#8b6119" stroke-width=".8"/><path d="M54-22C42-38 26-40 24-31C25-23 42-22 54-22ZM66-22C78-38 94-40 96-31C95-23 78-22 66-22Z" fill="#8b6119" opacity=".55"/><rect x="51" y="-29" width="18" height="15" rx="6" fill="url(#t)" stroke="#8b6119" stroke-width=".8"/>`,
      };
    }
    if (k == 5) {
      const w = dark ? ["#7c0d0b", "#b51d17", "#8d120e"] : ["#a5110d", "#dc2a1f", "#b0150f"],
        d =
          blur +
          ramp("w", [
            [0, w[0]],
            [0.3, w[1]],
            [1, w[2]],
          ]) +
          ramp("o", [
            [0, "#c08a26"],
            [0.35, "#ffedb0"],
            [0.65, "#e0a93a"],
            [1, "#a8741c"],
          ]);
      const cloud = (x, y, s) =>
        `<path transform="translate(${x} ${y}) scale(${s} ${Math.abs(s)})" d="M0 0h20q5 0 5-4t-5-4q-1-6-7-6t-7 5q-5-1-6 3q0 3 4 3t3-3" fill="none" stroke="url(#o)" stroke-width="2" stroke-linecap="round"/>`;
      const pocket = "M9 84Q34 86 44 96Q60 110 76 96Q86 86 111 84V182Q111 188 105 188H15Q9 188 9 182Z";
      return {
        back: `<defs>${d}</defs>${ground}<path d="M9 88L22 52Q24 46 30 46H90Q96 46 98 52L111 88V180H9Z" fill="${w[0]}"/><path d="M14 88L26 55Q27 51 31 51H89Q93 51 94 55L106 88" fill="none" stroke="url(#o)" stroke-width="1.4" opacity=".8"/>`,
        front: `<defs>${d}</defs><path d="${pocket}" fill="#000" opacity=".3" filter="url(#b)" transform="translate(0 -4)"/><path d="${pocket}" fill="url(#w)"/><path d="M9 84Q34 86 44 96Q60 110 76 96Q86 86 111 84" fill="none" stroke="url(#o)" stroke-width="2.6"/><path d="M15 95V178Q15 182 19 182H101Q105 182 105 178V95" fill="none" stroke="url(#o)" stroke-width="1.2"/>
        <circle cx="60" cy="141" r="23" fill="none" stroke="url(#o)" stroke-width="1.4"/><circle cx="60" cy="141" r="19" fill="url(#o)"/><circle cx="60" cy="141" r="15.5" fill="none" stroke="#8f5f14" stroke-width="1"/><rect x="54" y="135" width="12" height="12" fill="${w[2]}" stroke="#8f5f14"/><path d="M60 128.5v3M60 150.5v3M47.5 141h3M69.5 141h3" stroke="#8f5f14" stroke-width="2.4" stroke-linecap="round"/>${cloud(19, 177, 0.8)}${cloud(101, 177, -0.8)}${cloud(19, 116, 0.62)}${cloud(101, 116, -0.62)}`,
        lid: "",
      };
    }
    // A coal stove: iron takes the light in, so there is no shine on it, only a cut edge one step lighter. The window is dark until the fire is wanted.
    const [iron, edge, door, brick, ash] = dark
      ? ["#0d0b0a", "#38302c", "#1a1614", "#060505", "#4d4540"]
      : ["#3a332f", "#6a605a", "#4a423d", "#b3a89e", "#e9e4de"];
    const legs = "M20 160H34L30 188H22ZM86 160H100L98 188H90Z";
    return {
      back: `<defs>${blur}</defs>${ground}<path d="${R}" fill="${brick}"/><path d="M24 141Q42 131 60 134T96 130V141Z" fill="${ash}"/>`,
      front: `<path d="${legs}" fill="${iron}"/>${wall(iron).replace(O, "M14 6H106V160H14Z")}<path d="M6 0H114V8H6Z" fill="${iron}"/><path d="M6 0H114V1.6H6Z" fill="${edge}"/><path d="M10 158H110V166H10Z" fill="${iron}"/><path d="M10 158H110V159.6H10Z" fill="${edge}"/>
      <path fill-rule="evenodd" d="M22 16H98Q102 16 102 20V144Q102 148 98 148H22Q18 148 18 144V20Q18 16 22 16Z${R}" fill="${door}"/><path d="M19 19Q19 16.6 22 16.6H98Q101 16.6 101 19" fill="none" stroke="${edge}" stroke-width="1.2"/><path d="M12 34H20V46H12ZM12 118H20V130H12Z" fill="${edge}"/><path d="M103 74V94" stroke="${edge}" stroke-width="5" stroke-linecap="round"/>
      <path d="M48 153H72" stroke="${edge}" stroke-width="3" stroke-linecap="round"/>`,
      lid: `<path d="M22 0V-6Q60-12 98-6V0Z" fill="${iron}"/><path d="M22-6Q60-12 98-6" fill="none" stroke="${edge}" stroke-width="1.5"/><path d="M47-9V-17Q47-21 51-21H69Q73-21 73-17V-9" fill="none" stroke="${edge}" stroke-width="4.5"/>`,
    };
  }

  // The things themselves, drawn at radius 1 with the light from the upper left added after they are turned.
  const blob = (c, x, y, a, b, t = 0) => {
    c.beginPath();
    c.ellipse(x, y, a, b, t, 0, 7);
    c.fill();
  };
  const poly = (c, p) => {
    c.beginPath();
    p.forEach(([x, y], i) => (i ? c.lineTo(x, y) : c.moveTo(x, y)));
    c.closePath();
  };
  const line = (c, s, w, f) => {
    c.strokeStyle = s;
    c.lineWidth = w;
    c.lineCap = c.lineJoin = "round";
    c.beginPath();
    f();
    c.stroke();
  };
  const rnd = (n) => {
    let x = Math.imul(n + 11, 0x9e3779b1);
    x ^= x >>> 15;
    x = Math.imul(x, 0x85ebca6b);
    x ^= x >>> 13;
    return (x >>> 0) / 4294967296;
  };
  const THINGS = [
    () => {},
    (c, v) => {
      const h = ["#e8305a", "#f6b91d", "#25b58a", "#3c7df0", "#f47a20", "#9a55e0"][v % 6];
      c.fillStyle = h;
      c.globalAlpha = 0.72;
      for (const s of [-1, 1]) {
        poly(c, [
          [s * 0.6, 0],
          [s * 1.42, -0.6],
          [s * 1.26, -0.2],
          [s * 1.5, 0.05],
          [s * 1.24, 0.25],
          [s * 1.36, 0.62],
        ]);
        c.fill();
      }
      c.globalAlpha = 1;
      blob(c, 0, 0, 0.84, 0.78);
      c.save();
      c.beginPath();
      c.ellipse(0, 0, 0.84, 0.78, 0, 0, 7);
      c.clip();
      line(c, "#fff9", 0.17, () => {
        for (let i = -2; i < 3; i++) {
          c.moveTo(i * 0.42 - 0.4, -1);
          c.quadraticCurveTo(i * 0.42 + 0.35, 0, i * 0.42 - 0.1, 1);
        }
      });
      c.restore();
    },
    (c, v) => {
      c.fillStyle = ["#6b3a1c", "#7d4724", "#5a2f16", "#74411f"][v % 4];
      blob(c, 0, 0, 1.18, 0.86);
      line(c, "#2a1207", 0.2, () => {
        c.moveTo(-1.05, 0.08);
        c.bezierCurveTo(-0.4, -0.38, 0.35, 0.42, 1.05, -0.06);
      });
      line(c, "#a86b3c", 0.09, () => {
        c.moveTo(-0.95, -0.08);
        c.bezierCurveTo(-0.4, -0.52, 0.35, 0.24, 0.98, -0.2);
      });
    },
    () => {},
    (c, v) => {
      const b = "#b8713a",
        i = "#fffaf0";
      v %= 6;
      if (v == 0) {
        const p = [];
        for (let i = 0; i < 10; i++) {
          const a = (i * Math.PI) / 5 - Math.PI / 2,
            r = i % 2 ? 0.62 : 1.12;
          p.push([Math.cos(a) * r, Math.sin(a) * r]);
        }
        c.lineJoin = "round";
        c.lineWidth = 0.22;
        c.strokeStyle = c.fillStyle = b;
        poly(c, p);
        c.fill();
        c.stroke();
        line(c, i, 0.1, () => {
          p.forEach(([x, y], n) => (n ? c.lineTo(x * 0.76, y * 0.76) : c.moveTo(x * 0.76, y * 0.76)));
          c.closePath();
        });
        c.fillStyle = "#d1312b";
        blob(c, 0, 0, 0.17, 0.17);
      } else if (v == 1) {
        // a gingerbread person
        c.strokeStyle = c.fillStyle = b;
        c.lineCap = "round";
        blob(c, 0, -0.68, 0.42, 0.42);
        line(c, b, 0.46, () => {
          c.moveTo(-0.72, -0.1);
          c.lineTo(0.72, -0.1);
          c.moveTo(-0.1, 0);
          c.lineTo(-0.4, 0.86);
          c.moveTo(0.1, 0);
          c.lineTo(0.4, 0.86);
        });
        blob(c, 0, 0.12, 0.38, 0.5);
        line(c, i, 0.08, () => {
          c.arc(0, -0.64, 0.18, 0.3, 2.8);
          c.moveTo(-0.86, -0.24);
          c.lineTo(-0.7, 0.02);
          c.moveTo(0.86, -0.24);
          c.lineTo(0.7, 0.02);
          c.moveTo(-0.56, 0.84);
          c.lineTo(-0.24, 0.94);
          c.moveTo(0.56, 0.84);
          c.lineTo(0.24, 0.94);
        });
        c.fillStyle = i;
        blob(c, -0.15, -0.78, 0.06, 0.06);
        blob(c, 0.15, -0.78, 0.06, 0.06);
        c.fillStyle = "#d1312b";
        blob(c, 0, 0, 0.09, 0.09);
        c.fillStyle = "#2f8d57";
        blob(c, 0, 0.3, 0.09, 0.09);
      } else if (v == 2) {
        c.save();
        const f = (w) => () => {
          c.moveTo(-0.38, 1.05);
          c.lineTo(-0.38, -0.42);
          c.arc(0.04, -0.42, 0.42, Math.PI, 0.15);
        };
        line(c, "#fffdf8", 0.42, f());
        c.globalCompositeOperation = "source-atop";
        line(c, "#d3231f", 0.2, () => {
          for (let n = -6; n < 8; n++) {
            c.moveTo(-1.2, n * 0.36 + 0.3);
            c.lineTo(1, n * 0.36 - 0.5);
          }
        });
        c.restore();
      } else if (v == 3) {
        c.fillStyle = "#c98a4b";
        blob(c, 0, 0, 1.02, 1.02);
        c.fillStyle = "#4b2412";
        for (let n = 0; n < 8; n++)
          blob(
            c,
            Math.cos(n * 2.4) * 0.23 * Math.sqrt(n + 0.4),
            Math.sin(n * 2.4) * 0.23 * Math.sqrt(n + 0.4) * 1.3,
            0.14,
            0.12,
            n,
          );
      } else if (v == 4) {
        c.lineJoin = "round";
        c.lineWidth = 0.2;
        c.strokeStyle = c.fillStyle = "#2f8d57";
        poly(c, [
          [0, -1.1],
          [0.5, -0.35],
          [0.3, -0.35],
          [0.76, 0.3],
          [0.5, 0.3],
          [0.95, 0.86],
          [-0.95, 0.86],
          [-0.5, 0.3],
          [-0.76, 0.3],
          [-0.3, -0.35],
          [-0.5, -0.35],
        ]);
        c.fill();
        c.stroke();
        line(c, i, 0.1, () => {
          c.moveTo(-0.34, -0.4);
          c.quadraticCurveTo(0, -0.2, 0.34, -0.45);
          c.moveTo(-0.56, 0.24);
          c.quadraticCurveTo(0, 0.5, 0.56, 0.2);
        });
        c.fillStyle = "#ffd04d";
        [
          [0, -0.95],
          [-0.3, 0.62],
          [0.34, 0.66],
          [0.05, 0.02],
        ].forEach(([x, y]) => blob(c, x, y, 0.1, 0.1));
      } else {
        c.fillStyle = b;
        c.beginPath();
        c.moveTo(0, 1.05);
        c.bezierCurveTo(-1.6, -0.05, -0.9, -1.3, 0, -0.55);
        c.bezierCurveTo(0.9, -1.3, 1.6, -0.05, 0, 1.05);
        c.fill();
        c.fillStyle = "#d1312b";
        c.beginPath();
        c.moveTo(0, 0.76);
        c.bezierCurveTo(-1.14, -0.05, -0.68, -0.9, 0, -0.32);
        c.bezierCurveTo(0.68, -0.9, 1.14, -0.05, 0, 0.76);
        c.fill();
        line(c, i, 0.09, () => {
          c.moveTo(-0.5, -0.2);
          c.quadraticCurveTo(0, 0.2, 0.5, -0.2);
        });
      }
    },
    () => {},
    (c, v) => {
      const p = [],
        m = [(rnd(v) - 0.5) * 0.5, (rnd(v + 4) - 0.5) * 0.5],
        tone = ["#241e1b", "#2f2824", "#3b332e", "#292320", "#463d37"];
      for (let i = 0; i < 7; i++) {
        const a = ((i + rnd(i + v * 9) * 0.5) / 7) * 6.283,
          r = 0.92 + rnd(i * 3 + v * 7) * 0.26;
        p.push([Math.cos(a) * r, Math.sin(a) * r]);
      }
      p.forEach((q, i) => {
        c.fillStyle = c.strokeStyle = tone[(i * 2 + v) % 5];
        c.lineWidth = 0.03;
        poly(c, [m, q, p[(i + 1) % 7]]);
        c.fill();
        c.stroke();
      });
    },
  ];
  const TURNS = 16,
    KIND_COUNT = 6;
  let art = [];
  function drawThings(k, r, px) {
    art = [];
    if (!r) return;
    const size = Math.ceil(r * px * 3.3),
      pic = (v, t, back) => {
        const q = document.createElement("canvas");
        q.width = q.height = size;
        const c = q.getContext("2d");
        c.translate(size / 2, size / 2);
        c.save();
        c.rotate((t / TURNS) * 6.283);
        c.scale(r * px, r * px);
        THINGS[k](c, v);
        c.restore();
        c.globalCompositeOperation = "source-atop";
        const g = c.createLinearGradient(-r * px, -r * px, r * px, r * px);
        if (k == 6) {
          // ash lies on what faces up
          const a = c.createLinearGradient(0, -r * px, 0, r * px * 0.5);
          a.addColorStop(0, "#cfc4bbb0");
          a.addColorStop(0.45, "#cfc4bb38");
          a.addColorStop(1, "#cfc4bb00");
          c.fillStyle = a;
          c.fillRect(-size, -size, 2 * size, 2 * size);
        } else {
          g.addColorStop(0, "#ffffff8c");
          g.addColorStop(0.35, "#ffffff10");
          g.addColorStop(0.6, "#00000000");
          g.addColorStop(1, k == 0 ? "#7a5a2080" : "#00000070");
          c.fillStyle = g;
          c.fillRect(-size, -size, 2 * size, 2 * size);
        }
        if (k == 1) {
          c.fillStyle = "#fffe";
          blob(c, -r * px * 0.32, -r * px * 0.36, r * px * 0.2, r * px * 0.12, -0.7);
        }
        if (back) {
          c.fillStyle = ["#0b1f5599", "#ffffff66", "#1a0b049c", "", "#071f1a99", "", "#0705048a"][k];
          c.fillRect(-size, -size, 2 * size, 2 * size);
        }
        return q;
      };
    for (let v = 0; v < KIND_COUNT; v++) {
      art[v] = [[], []];
      for (let t = 0; t < TURNS; t++) {
        art[v][0][t] = pic(v, t);
        art[v][1][t] = pic(v, t, 1);
      }
    }
  }

  // Banknotes of no country, standing in the envelope one behind the other.
  function note(v, px) {
    const q = document.createElement("canvas");
    q.width = 84 * px;
    q.height = 100 * px;
    const c = q.getContext("2d");
    c.scale(px, px);
    const [a, b, d] = [
      ["#8fd0b4", "#d9f1e4", "#1d6b4d"],
      ["#9dbcf0", "#dfe9fb", "#274f9c"],
      ["#f3a9a0", "#fde3dc", "#a03327"],
      ["#c3aeea", "#ece4fa", "#5d3f9e"],
    ][v % 4];
    const g = c.createLinearGradient(0, 0, 84, 60);
    g.addColorStop(0, b);
    g.addColorStop(0.5, a);
    g.addColorStop(1, b);
    c.fillStyle = g;
    c.beginPath();
    c.roundRect(1, 1, 82, 98, 3);
    c.fill();
    c.strokeStyle = "#0004";
    c.lineWidth = 0.8;
    c.stroke();
    c.strokeStyle = d;
    c.lineWidth = 1;
    c.globalAlpha = 0.75;
    c.strokeRect(5.5, 5.5, 73, 89);
    c.lineWidth = 0.6;
    for (let i = 0; i < 5; i++) {
      c.beginPath();
      for (let x = 8; x <= 76; x += 2) {
        const y = 12 + i * 2.2 + Math.sin(x / 5 + i) * 2.2;
        x == 8 ? c.moveTo(x, y) : c.lineTo(x, y);
      }
      c.stroke();
    }
    c.beginPath();
    c.arc(42, 48, 17, 0, 7);
    c.stroke();
    c.globalAlpha = 1;
    c.fillStyle = d;
    for (const x of [14, 70]) {
      c.beginPath();
      c.arc(x, 15, 4.5, 0, 7);
      c.fill();
    }
    return q;
  }
  // Rice is far too fine to count: a bed of thousands of grains with a surface that is poured on, scooped from and slides when it is steep.
  function grain(c, x, y, a, l, tone) {
    c.save();
    c.translate(x, y);
    c.rotate(a);
    const g = c.createLinearGradient(0, -l * 0.17, 0, l * 0.17);
    g.addColorStop(0, tone[0]);
    g.addColorStop(0.55, tone[1]);
    g.addColorStop(1, tone[2]);
    c.fillStyle = g;
    c.beginPath();
    c.moveTo(-l / 2, 0);
    c.bezierCurveTo(-l * 0.36, -l * 0.19, l * 0.3, -l * 0.2, l / 2, -l * 0.03);
    c.bezierCurveTo(l * 0.36, l * 0.17, -l * 0.32, l * 0.18, -l / 2, 0);
    c.fill();
    c.restore();
  }
  const RICE = [
    ["#c3c6d2", "#b3b8c8", "#9aa1b6"],
    ["#ecebea", "#dfdfe2", "#c0c4d0"],
    ["#ffffff", "#f9f7f1", "#d9d8d6"],
  ];
  let bed = null;
  function riceBed(px) {
    bed = document.createElement("canvas");
    bed.width = 120 * px;
    bed.height = 190 * px;
    const c = bed.getContext("2d");
    c.scale(px, px);
    c.fillStyle = "#97a0b8";
    c.fillRect(0, 0, 120, 190);
    RICE.forEach((tone, n) => {
      for (let i = 0; i < [700, 1300, 2300][n]; i++) {
        const x = rnd(i * 5 + n) * 120,
          y = 30 + rnd(i * 7 + n + 9) * 140,
          t = (rnd(i * 3 + n) - 0.5) * (rnd(i + 99) < 0.3 ? 3 : 1.7),
          l = 5.4 + rnd(i * 11) * 1.2;
        if (n) grain(c, x + 0.3, y + 0.45, t, l + 0.3, SHADE);
        grain(c, x, y, t, l, tone);
      }
    });
  }
  const SHADE = ["#5a608055", "#5a608055", "#5a608055"];
  class Rice {
    constructor(k) {
      const [a, b, w] = HOLDERS[k].room;
      this.a = a;
      this.b = b;
      this.x0 = 8;
      this.n = 53;
      this.floor = [];
      this.h = new Float32Array(this.n);
      for (let i = 0; i < this.n; i++) {
        let y = b;
        const d = Math.abs(this.x0 + i * 2 - 60);
        while (y > a && half(k, y) - w < d) y--;
        this.floor.push(y);
      }
      this.most = this.floor.reduce((s, f) => s + Math.max(0, f - a - 9), 0);
      this.air = [];
      this.debt = 0;
    }
    fill(level) {
      const want = level * this.most;
      let lo = 0,
        hi = 150;
      for (let t = 0; t < 24; t++) {
        const m = (lo + hi) / 2;
        let s = 0;
        for (let i = 0; i < this.n; i++)
          s += this.h[i] = Math.max(0, this.floor[i] - (this.b - m) - Math.abs(i - 26) * 0.14 - Math.sin(i * 0.5) * 0.7);
        s < want ? (lo = m) : (hi = m);
      }
      if (level <= 0) this.h.fill(0);
      this.air = [];
      this.debt = 0;
      this.now = want;
    }
    move(d) {
      this.debt += d;
    }
    step() {
      const { h, floor, n } = this,
        rate = Math.max(26, Math.abs(this.debt) / 34);
      if (this.debt > 0) {
        const v = Math.min(rate, this.debt);
        this.debt -= v;
        const m = 9;
        for (let i = 0; i < m; i++)
          this.air.push({
            x: 60 + (Math.random() - 0.5) * 13,
            y: -22 - Math.random() * 14,
            vx: (Math.random() - 0.5) * 0.35,
            vy: 2.6 + Math.random(),
            a: Math.random() * 3,
            s: (Math.random() - 0.5) * 0.3,
            v: v / m,
          });
      } else if (this.debt < 0) {
        let v = Math.min(rate, -this.debt);
        this.debt += v;
        for (let q = 0; q < 6 && v > 0.01; q++) {
          const c = 26 + Math.sin(performance.now() / 90) * 7;
          let sum = 0;
          for (let i = 0; i < n; i++) sum += h[i] > 0 ? Math.exp(-((i - c) ** 2) / 70) : 0;
          if (!sum) break;
          let got = 0;
          for (let i = 0; i < n; i++)
            if (h[i] > 0) {
              const t = Math.min(h[i], (v * Math.exp(-((i - c) ** 2) / 70)) / sum);
              h[i] -= t;
              got += t;
            }
          v -= got;
        }
        for (let i = 0; i < 8; i++) {
          const c = (20 + Math.random() * 13) | 0;
          this.air.push({
            x: this.x0 + c * 2,
            y: floor[c] - h[c],
            vx: (60 - this.x0 - c * 2) * 0.03 + (Math.random() - 0.5) * 0.9,
            vy: -5.4 - Math.random() * 2.4,
            a: Math.random() * 3,
            s: (Math.random() - 0.5) * 0.5,
            up: 1,
            life: 1,
          });
        }
      }
      for (let q = 0; q < 40; q++)
        for (let i = 0; i < n - 1; i++) {
          const d = floor[i] - h[i] - (floor[i + 1] - h[i + 1]),
            lim = 0.8;
          if (d < -lim) {
            const t = Math.min(h[i], (-d - lim) * 0.25);
            h[i] -= t;
            h[i + 1] += t;
          } else if (d > lim) {
            const t = Math.min(h[i + 1], (d - lim) * 0.25);
            h[i + 1] -= t;
            h[i] += t;
          }
        }
      this.air = this.air.filter((g) => {
        g.vy += 0.2;
        g.x += g.vx;
        g.y += g.vy;
        g.a += g.s;
        if (g.up) {
          if (g.y < 30) g.life -= 0.05;
          if (g.y > -4 && g.y < 40) g.x = Math.max(42, Math.min(78, g.x));
          return g.life > 0 && !(g.vy > 0 && g.y > 30);
        }
        const i = Math.max(0, Math.min(n - 1, Math.round((g.x - this.x0) / 2)));
        if (g.y >= floor[i] - h[i]) {
          if (g.v) for (let q = -1; q < 2; q++) h[Math.max(0, Math.min(n - 1, i + q))] += g.v / 3;
          return false;
        }
        return true;
      });
      return Math.abs(this.debt) > 0.01 || this.air.length;
    }
    poke(x) {
      for (let i = 0; i < 14; i++) {
        const c = Math.max(3, Math.min(this.n - 4, Math.round((x - this.x0) / 2 + (Math.random() - 0.5) * 16)));
        if (this.h[c] > 3)
          this.air.push({
            x: this.x0 + c * 2,
            y: this.floor[c] - this.h[c] - 1,
            vx: (Math.random() - 0.5) * 1.3,
            vy: -1.6 - Math.random() * 1.6,
            a: Math.random() * 3,
            s: (Math.random() - 0.5) * 0.5,
          });
      }
    }
    paint(c, clip) {
      const { h, floor, n } = this,
        top = (i) => floor[i] - h[i];
      if (h.some((v) => v > 0.4)) {
        c.save();
        c.clip(clip);
        c.save();
        c.beginPath();
        c.moveTo(this.x0 - 4, this.b + 4);
        for (let i = 0; i < n; i++) c.lineTo(this.x0 + i * 2, h[i] > 0.4 ? top(i) : floor[i] + 3);
        c.lineTo(this.x0 + n * 2 + 2, this.b + 4);
        c.closePath();
        c.clip();
        c.drawImage(bed, 0, 0, 120, 190);
        const g = c.createLinearGradient(8, 0, 112, 0);
        g.addColorStop(0, "#2a1f4a66");
        g.addColorStop(0.25, "#0000");
        g.addColorStop(0.7, "#0000");
        g.addColorStop(1, "#2a1f4a88");
        c.fillStyle = g;
        c.fillRect(0, 0, 120, 190);
        c.restore();
        for (let i = 1; i < n - 1; i++)
          if (h[i] > 0.8)
            for (let q = 0; q < 3; q++)
              grain(
                c,
                this.x0 + i * 2 + rnd(i * 9 + q) * 2,
                top(i) + rnd(i * 4 + q) * 2.4 - 0.5,
                Math.atan2(top(i + 1) - top(i - 1), 4) + (rnd(i * 3 + q) - 0.5) * 1.1,
                5.6,
                RICE[q ? 2 : 1],
              );
        c.restore();
      }
      for (const g of this.air) {
        c.globalAlpha = g.up ? Math.max(0, g.life) : 1;
        grain(c, g.x, g.y, g.a, 5.6, RICE[2]);
      }
      c.globalAlpha = 1;
    }
  }
  // Each jar holds as many things as its money: they lie on each other, roll, and jump out through the neck.
  const still = matchMedia("(prefers-reduced-motion:reduce)");
  // Coal glows in the order of its flame, which cinder.css brings from themes/cinder/theme.json.
  const AT = [0, 0.34, 0.56, 0.8, 1];
  let FIRE = [];
  const fire = (t) => {
    t = Math.max(0, Math.min(1, t));
    let i = 1;
    while (t > AT[i]) i++;
    const u = (t - AT[i - 1]) / (AT[i] - AT[i - 1]);
    return FIRE[i].map((v, n) => Math.round(FIRE[i - 1][n] + (v - FIRE[i - 1][n]) * u)).join();
  };
  class Pile {
    constructor(body) {
      this.notes = [];
      this.c = document.createElement("canvas");
      this.c.className = "things";
      this.body = body;
      this.all = [];
      this.out = [];
      this.level = 0;
      this.wave = new Float32Array(26);
      this.push = new Float32Array(26);
      this.depth = 0;
    }
    dress(k, dark, px, colour) {
      this.k = k;
      this.px = px;
      this.colour = colour;
      this.c.width = 160 * px;
      this.c.height = 256 * px;
      this.clip = new Path2D(room(k));
      this.r = HOLDERS[k].r;
      this.most = HOLDERS[k].notes || 0;
      const [a, b, w] = HOLDERS[k].room;
      let s = 0;
      for (let y = a; y < b; y += 2) s += 4 * (half(k, y) - w);
      this.full = this.r ? Math.floor((s * 0.8) / (Math.PI * this.r * this.r)) : 0;
      this.heat = k == 6 && this.lit ? 1 : 0;
      this.all = [];
      this.out = [];
      this.wait = 0;
      const n = this.count();
      for (let i = 0, x = 0, y = b - this.r; i < n; i++) {
        const h = half(k, y) - w - this.r;
        if (x > 2 * h) {
          x = 0;
          y -= this.r * 1.8;
        }
        this.add(60 - h + x + (rnd(i) - 0.5) * this.r, Math.max(y - rnd(i + 50) * this.r * 1.6, a + this.r), i);
        x += this.r * 2.05;
      }
      this.notes = [];
      if (this.most) {
        this.bills = [0, 1, 2, 3].map((v) => note(v, px));
        for (let i = 0; i < this.most; i++) this.notes.push({ at: i < this.bank() ? 1 : 0, to: i < this.bank() ? 1 : 0, v: 0 });
      }
      this.drops = [];
      this.rice = HOLDERS[k].grain ? new Rice(k) : null;
      this.rice?.fill(this.level);
      this.depth = this.level;
      this.wave.fill(0);
      this.push.fill(0);
      for (let i = 0; i < 150 && n; i++) this.step();
      this.rest = 0;
      this.paint();
    }
    bank() {
      return this.level > 0 ? Math.max(1, Math.round(this.most * this.level)) : 0;
    }
    count() {
      return this.level > 0 ? Math.max(1, Math.round(this.full * this.level)) : 0;
    }
    add(x, y, i, vy = 0) {
      this.all.push({ x, y, ox: x, oy: y - vy, a: rnd(i * 7 + 3) * 6.283, v: Math.floor(rnd(i * 3 + 1) * KIND_COUNT) });
    }
    set(level) {
      const was = this.level;
      this.level = level;
      if ((!this.k && this.k !== 0) || level == was) return;
      if (this.rice) {
        if (still.matches) {
          this.rice.fill(level);
          this.paint();
          return;
        }
        this.rice.move((level - was) * this.rice.most);
      } else if (this.most) {
        const n = this.bank();
        this.notes.forEach((t, i) => {
          t.to = i < n ? 1 : 0;
          t.v = t.at == t.to ? t.v : 0;
          t.late = t.to ? i * 2 : (this.most - i) * 2;
          if (still.matches) t.at = t.to;
        });
        if (still.matches) {
          this.paint();
          return;
        }
      } else if (this.r) {
        const d = this.count() - this.all.length - this.wait;
        if (d > 0) this.wait += d;
        else {
          const cut = Math.min(this.wait, -d);
          this.wait -= cut;
          this.all
            .sort((a, b) => a.y - b.y)
            .splice(0, -d - cut)
            .forEach((t, i) => {
              if (i < 40)
                this.out.push({ ...t, vx: (60 - t.x) * 1.2 + (rnd(i) - 0.5) * 90, vy: -330 - rnd(i + 5) * 170, life: 1 });
            });
        }
        if (still.matches) {
          while (this.wait > 0) {
            this.wait--;
            this.add(60 + (rnd(this.wait) - 0.5) * 30, 40 - this.wait * 2, this.wait);
          }
          for (let i = 0; i < 300; i++) this.step();
          this.out = [];
          this.paint();
          return;
        }
      } else {
        if (level < was)
          for (let i = 0; i < 16; i++)
            this.drops.push({
              x: 60 + (rnd(i) - 0.5) * 16,
              y: HOLDERS[this.k].room[1] - 150 * was,
              vx: (rnd(i + 7) - 0.5) * 1.3,
              vy: -6 - rnd(i + 3) * 3.4,
              r: 1.2 + rnd(i + 5) * 2.6,
              life: 1,
            });
        for (let i = 8; i < 18; i++) this.push[i] += level < was ? -3.5 : 1;
        if (still.matches) {
          this.depth = level;
          this.push.fill(0);
          this.paint();
          return;
        }
      }
      this.body.classList.add("open");
      clearTimeout(this.shut);
      this.shut = setTimeout(() => this.body.classList.remove("open"), 900 + Math.min(900, this.wait * 12));
      this.wake();
    }
    choose(on) {
      on = on ? 1 : 0;
      if (this.lit === on) return;
      this.lit = on;
      if (this.k != 6) return;
      if (still.matches) {
        this.heat = on;
        this.paint();
      } else this.wake();
    }
    poke(x, y) {
      if (still.matches) return;
      if (this.k == 6) {
        if (this.lit) this.heat = 1.12;
        this.wake();
        return;
      }
      if (this.rice) this.rice.poke(x);
      else if (this.most)
        this.notes.forEach((t, i) => {
          t.hop = (t.hop || 0) + 1;
          t.hopv = 0.5 + rnd(i) * 0.8;
        });
      else if (this.r)
        this.all.forEach((t) => {
          const d = Math.hypot(t.x - x, t.y - y),
            f = Math.max(0, 1 - d / 46);
          t.ox -= ((t.x - x) / (d + 1)) * f * 3;
          t.oy += f * 4.5;
        });
      else {
        const i = Math.round(((x - 8) / 104) * 25);
        for (let n = 0; n < 26; n++) this.push[n] -= 7 * Math.exp(-((n - i) ** 2) / 7);
      }
      this.heat = 1;
      this.wake();
    }
    wake() {
      this.rest = 0;
      if (!Pile.on) {
        Pile.on = 1;
        Pile.last = performance.now();
        Pile.debt = 0;
        requestAnimationFrame(Pile.turn);
      }
    }
    step() {
      const { k, r } = this,
        [a, b, w, neck] = HOLDERS[k].room;
      let speed = 0;
      if (this.wait > 0 && (this.beat = (this.beat || 0) + 1) % 2 == 0)
        for (let n = 0, m = Math.max(1, Math.ceil(this.full / 90)); n < m && this.wait > 0; n++) {
          this.wait--;
          this.add(60 + (Math.random() - 0.5) * neck, -18 - n * r * 2, (this.serial = (this.serial || 100) + 1), 2.2);
        }
      const all = this.all;
      for (const t of all) {
        let vx = (t.x - t.ox) * 0.985,
          vy = (t.y - t.oy) * 0.985;
        const s = Math.hypot(vx, vy);
        if (s > r * 0.9) {
          vx *= (r * 0.9) / s;
          vy *= (r * 0.9) / s;
        }
        if (s < 0.012) {
          vx = vy = 0;
        }
        t.ox = t.x;
        t.oy = t.y;
        t.x += vx;
        t.y += vy + 0.16;
      }
      const cell = r * 2,
        grid = new Map(),
        key = (x, y) => x * 999 + y;
      all.forEach((t) => {
        const g = key((t.x / cell) | 0, Math.floor(t.y / cell));
        (grid.get(g) || grid.set(g, []).get(g)).push(t);
      });
      for (let n = 0; n < 4; n++) {
        for (const t of all) {
          const cx = (t.x / cell) | 0,
            cy = Math.floor(t.y / cell);
          for (let i = -1; i < 2; i++)
            for (let j = -1; j < 2; j++) {
              const g = grid.get(key(cx + i, cy + j));
              if (g)
                for (const o of g) {
                  if (o === t) continue;
                  const dx = o.x - t.x,
                    dy = o.y - t.y,
                    d = dx * dx + dy * dy;
                  if (d < cell * cell && d > 1e-6) {
                    const q = Math.sqrt(d),
                      f = ((cell - q) / q) * 0.25;
                    t.x -= dx * f;
                    t.y -= dy * f;
                    o.x += dx * f;
                    o.y += dy * f;
                    const sx = (t.x - t.ox - o.x + o.ox) * 0.04,
                      sy = (t.y - t.oy - o.y + o.oy) * 0.04;
                    t.x -= sx;
                    t.y -= sy;
                    o.x += sx;
                    o.y += sy;
                  }
                }
            }
        }
        for (const t of all) {
          const h = (t.y < a ? neck + r : half(k, t.y) - w) - r;
          if (t.x < 60 - h) t.x = 60 - h;
          else if (t.x > 60 + h) t.x = 60 + h;
          if (t.y > b - r) {
            t.y = b - r;
            t.x -= (t.x - t.ox) * 0.3;
          }
        }
      }
      for (const t of all) {
        const s = Math.abs(t.x - t.ox) + Math.abs(t.y - t.oy - 0.0);
        speed = Math.max(speed, s);
        if (s > 0.05) t.a += (t.x - t.ox) / r;
      }
      this.speed = speed;
    }
    tick() {
      if (this.rice) this.speed = this.rice.step() ? 1 : 0;
      else if (this.most) {
        let m = 0;
        this.notes.forEach((t) => {
          if (t.late > 0) {
            t.late--;
            m = 1;
            return;
          }
          const d = t.to - t.at;
          if (Math.abs(d) > 0.002) {
            t.at += d * 0.13;
            m = 1;
          } else t.at = t.to;
          t.hopv = ((t.hopv || 0) - (t.hop || 0) * 0.05) * 0.9;
          t.hop = (t.hop || 0) + t.hopv;
          m = Math.max(m, Math.abs(t.hop) * 0.2, Math.abs(t.hopv));
        });
        this.speed = m;
      } else if (this.r) {
        this.step();
        for (const o of this.out) {
          if (this.k == 6) {
            o.y += 0.12;
            o.life -= 1 / 46;
            continue;
          }
          o.vy += 900 / 60;
          o.x += o.vx / 60;
          o.y += o.vy / 60;
          o.a += 0.12;
          o.life -= 1 / 42;
        }
        this.out = this.out.filter((o) => o.life > 0);
      } else {
        const d = this.level - this.depth;
        this.depth += d * 0.07;
        let m = Math.abs(d) * 40;
        const w = this.wave,
          p = this.push;
        for (let i = 0; i < 26; i++)
          p[i] = (p[i] + ((w[Math.max(0, i - 1)] + w[Math.min(25, i + 1)]) / 2 - w[i]) * 0.32 - w[i] * 0.02) * 0.965;
        for (let i = 0; i < 26; i++) {
          w[i] += p[i] * 0.3;
          m = Math.max(m, Math.abs(w[i]), Math.abs(p[i]));
        }
        if (d > 0.01) for (let i = 11; i < 15; i++) p[i] += (Math.random() - 0.4) * 1.1;
        this.drops = this.drops.filter((o) => {
          o.vy += 0.2;
          o.x += o.vx;
          o.y += o.vy;
          if (o.y > -4 && o.y < 40) o.x = Math.max(44, Math.min(76, o.x));
          if (o.y < 20) o.life -= 0.045;
          return o.life > 0 && !(o.vy > 0 && o.y > 30);
        });
        this.speed = Math.max(m * 0.4, this.drops.length);
      }
      const want = this.k == 6 && this.lit ? 1 : 0,
        gap = want - (this.heat || 0);
      this.heat = Math.abs(gap) < 0.01 ? want : this.heat + gap * (gap > 0 ? 0.17 : 0.08);
      this.rest = this.speed < 0.09 && !this.wait && !this.out.length && this.heat == want ? this.rest + 1 : 0;
      return this.rest < 20 && (this.age = (this.age || 0) + 1);
    }
    paint() {
      const c = this.c.getContext("2d"),
        { k, px, r } = this,
        [a, b, w] = HOLDERS[k].room;
      c.setTransform(1, 0, 0, 1, 0, 0);
      c.clearRect(0, 0, this.c.width, this.c.height);
      c.setTransform(px, 0, 0, px, 20 * px, 56 * px);
      if (this.rice) this.rice.paint(c, this.clip);
      else if (this.most)
        this.notes.toReversed().forEach((t, n) => {
          const i = this.most - 1 - n;
          if (t.at <= 0.004) return;
          c.save();
          c.globalAlpha = Math.min(1, t.at * 1.6);
          const y = 80 - i * 7.4 - (1 - t.at) * 70 - (t.hop || 0) * (1 + i * 0.25);
          c.translate(60, y + 50);
          c.rotate((rnd(i + 3) - 0.5) * 0.13);
          c.shadowColor = "#0005";
          c.shadowBlur = 3 * px;
          c.drawImage(this.bills[Math.floor(rnd(i * 5 + 2) * 4)], -42, -50, 84, 100);
          c.restore();
        });
      else if (r) {
        const s = art[0][0][0].width / px,
          put = (t, back, x = 0, y = 0) =>
            c.drawImage(
              art[t.v][back][((Math.round((t.a / 6.283) * TURNS) % TURNS) + TURNS) % TURNS],
              t.x + x - s / 2,
              t.y + y - s / 2,
              s,
              s,
            );
        c.save();
        c.clip(this.clip);
        for (const t of this.all) if (t.y > a + r * 2) put(t, 1, r * 0.95, -r * 0.35);
        c.restore();
        for (const t of this.all) put(t, 0);
        c.save();
        c.clip(this.clip);
        const g = c.createLinearGradient(0, a, 0, b);
        g.addColorStop(0.35, "#0000");
        g.addColorStop(1, "#0003");
        c.globalCompositeOperation = "source-atop";
        c.fillStyle = g;
        c.fillRect(0, a, 120, b - a);
        if (k == 6 && this.all.length && this.heat > 0.01) {
          // one even heat right through the coal, and what lies behind it takes the colour too
          const e = this.heat * 0.76,
            m = Math.max(0, Math.min(1, (e - 0.12) / 0.5)),
            f = fire(e),
            low = c.createLinearGradient(0, a, 0, b);
          low.addColorStop(0, `rgba(${f},${m * 0.74})`);
          low.addColorStop(1, `rgba(${f},${m * 0.93})`);
          c.fillStyle = low;
          c.fillRect(0, a, 120, b - a);
          c.globalCompositeOperation = "destination-over";
          const deep = c.createLinearGradient(0, a, 0, b);
          deep.addColorStop(0, `rgba(${fire(e * 0.44)},${m * 0.95})`);
          deep.addColorStop(1, `rgba(${fire(e * 0.7)},${m * 0.95})`);
          c.fillStyle = deep;
          c.fillRect(0, a, 120, b - a);
        }
        c.restore();
        for (const o of this.out) {
          c.globalAlpha = Math.min(1, o.life * 2);
          if (k == 6) {
            const h = Math.sin((Math.min(1, (1 - o.life) * 2.2) * Math.PI) / 2),
              w = o.life < 0.55 ? 1 : 0;
            c.save();
            c.clip(this.clip);
            c.translate(o.x, o.y);
            c.scale(1, 0.35 + 0.65 * Math.min(1, o.life * 1.8));
            c.translate(-o.x, -o.y);
            put(o, 0);
            c.globalAlpha *= 0.85;
            c.fillStyle = w ? `rgb(200,190,181)` : `rgba(${fire(h * 0.8)},${h})`;
            blob(c, o.x, o.y, r, r);
            c.restore();
          } else put(o, 0);
        }
        c.globalAlpha = 1;
      } else {
        const pour = this.level - this.depth;
        if (pour > 0.02) {
          c.fillStyle = this.colour[1];
          const w = 1.4 + Math.min(1, pour * 3) * 1.8;
          c.beginPath();
          c.moveTo(60 - w * 1.5, -30);
          c.lineTo(60 + w * 1.5, -30);
          c.lineTo(60 + w, b - 150 * this.depth + 4);
          c.lineTo(60 - w, b - 150 * this.depth + 4);
          c.fill();
        }
        for (const o of this.drops) {
          c.globalAlpha = Math.max(0, o.life);
          c.fillStyle = this.colour[1];
          c.beginPath();
          c.ellipse(o.x, o.y, o.r * 0.85, o.r * (1 + Math.abs(o.vy) * 0.05), Math.atan2(-o.vx, o.vy), 0, 7);
          c.fill();
        }
        c.globalAlpha = 1;
        if (this.depth > 0.004) {
          const top = b - 150 * this.depth;
          c.save();
          c.clip(this.clip);
          const line = () => {
            c.beginPath();
            c.moveTo(0, top + this.wave[0]);
            for (let i = 1; i < 26; i++) c.lineTo(i * 4.8, top + this.wave[i]);
          };
          line();
          c.lineTo(120, b + 9);
          c.lineTo(0, b + 9);
          c.closePath();
          const g = c.createLinearGradient(0, top, 0, b);
          g.addColorStop(0, this.colour[0]);
          g.addColorStop(1, this.colour[1]);
          c.fillStyle = g;
          c.fill();
          line();
          c.strokeStyle = this.colour[2];
          c.lineWidth = 2.2;
          c.stroke();
          c.restore();
        }
      }
    }
    static turn(now) {
      Pile.debt = Math.min(Pile.debt + now - Pile.last, 50);
      Pile.last = now;
      let n = 0;
      while (Pile.debt >= 16.6) {
        Pile.debt -= 16.6;
        n++;
      }
      let on = 0;
      for (const { pile: p } of Holder.all) {
        if (p.rest >= 20) continue;
        for (let i = 0; i < n; i++) p.tick();
        p.paint();
        if (p.rest < 20) on = 1;
      }
      if (on) requestAnimationFrame(Pile.turn);
      else Pile.on = 0;
    }
  }
  const NAMES = ["porcelain", "glass", "paper", "ink", "christmas", "tet", "cinder"];
  const root = document.documentElement;
  const STYLE = `
:host { --u: calc(var(--cino-holder-scale, 1) * 1px); display: inline-block; position: relative; width: calc(120 * var(--u)); height: calc(188 * var(--u)); margin-top: calc(45 * var(--u)); }
:host([hidden]) { display: none; }
.body > * { position: absolute; left: calc(-20 * var(--u)); top: calc(-56 * var(--u)); width: calc(160 * var(--u)); height: calc(256 * var(--u)); background: 0 0 / 100% 100% no-repeat; pointer-events: none; }
.lid { transition: transform .32s cubic-bezier(.2, .8, .2, 1); transform-origin: 82% 22%; }
.open .lid { transform: translate(calc(14 * var(--u)), calc(-7 * var(--u))) rotate(22deg); }
@media (prefers-reduced-motion: reduce) { .lid { transition: none; } }`;

  // What all holders of a page share: the drawings of the material in use.
  let worn = "",
    dress = null;
  function prepare(px) {
    const css = getComputedStyle(root);
    const k = Math.max(0, NAMES.indexOf(root.dataset.cinoMaterial));
    const dark = css.colorScheme === "dark";
    const heat = [1, 2, 3, 4].map((i) => css.getPropertyValue(`--cino-heat-${i}`).trim());
    const id = [k, dark, px, heat].join();
    if (id === worn) return;
    worn = id;
    FIRE = [[0, 0, 0], ...heat.map((c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) || 0))];
    const { back, front, lid } = vessel(k, dark);
    dress = { k, dark, px, back: svg(back), front: svg(front), lid: lid ? svg(lid) : "none" };
    drawThings(k, HOLDERS[k].r, px);
    if (HOLDERS[k].grain) riceBed(px);
  }

  class Holder extends HTMLElement {
    static all = new Set();
    static observedAttributes = ["value", "selected"];

    constructor() {
      super();
      const shadow = this.attachShadow({ mode: "open" });
      shadow.innerHTML = `<style>${STYLE}</style><div class="body"><i class="back"></i><i class="front"></i><i class="lid"></i></div>`;
      this.body = shadow.querySelector(".body");
      this.pile = new Pile(this.body);
      this.body.querySelector(".front").before(this.pile.c);
      this.addEventListener("pointerdown", (e) => {
        const r = this.getBoundingClientRect();
        this.pile.poke(((e.clientX - r.left) / r.width) * 120, ((e.clientY - r.top) / r.width) * 120);
      });
    }

    get value() {
      return Math.max(0, Math.min(1, Number(this.getAttribute("value")) || 0));
    }
    set value(v) {
      this.setAttribute("value", v);
    }
    get selected() {
      return this.hasAttribute("selected");
    }
    set selected(on) {
      this.toggleAttribute("selected", Boolean(on));
    }

    connectedCallback() {
      if (!this.hasAttribute("aria-label")) this.setAttribute("aria-hidden", "true");
      else if (!this.hasAttribute("role")) this.setAttribute("role", "img");
      Holder.all.add(this);
      sizes.observe(this);
      this.wear();
    }

    disconnectedCallback() {
      Holder.all.delete(this);
      sizes.unobserve(this);
      this.look = "";
    }

    attributeChangedCallback(name) {
      if (name === "selected") this.pile.choose(this.selected);
      else if (this.look) this.pile.set(this.value);
    }

    // Draw it anew when the material, light or dark, or the size has changed.
    wear() {
      const width = this.clientWidth;
      if (!width) return;
      prepare((width / 120) * Math.min(3, devicePixelRatio || 1));
      if (this.look === worn) return;
      this.look = worn;
      for (const name of ["back", "front", "lid"]) this.body.querySelector(`.${name}`).style.backgroundImage = dress[name];
      this.pile.level = this.value;
      this.pile.dress(dress.k, dress.dark, dress.px, INK);
    }
  }
  const INK = ["#2a2d36", "#0b0c10", "#8d94a4"];

  let asked = 0;
  const again = () => {
    if (asked) return;
    asked = requestAnimationFrame(() => {
      asked = 0;
      for (const h of Holder.all) h.wear();
    });
  };
  new MutationObserver(again).observe(root, {
    attributes: true,
    attributeFilter: ["data-cino-material", "data-theme", "data-accent"],
  });
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", again);
  addEventListener("resize", again);
  const sizes = new ResizeObserver(again); // also when a hidden one is shown
  customElements.define("cino-holder", Holder);
})();
