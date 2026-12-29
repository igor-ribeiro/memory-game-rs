// How the game feels: sounds, particles, card motion and vibration. No files, all made here.
// `effects.rs` says what happened; animations that CSS can do alone are in `effects.css`.
// The audio and the particles come from Pedrito's `sound.ts` and `feel.ts`, and the riser from Scoop.

const calm = matchMedia("(prefers-reduced-motion: reduce)");

// ---------- Sound switch, kept on this device

const KEY = "memory-game:sound";
let on = true;
try {
  on = localStorage.getItem(KEY) !== "off";
} catch {
  // No storage: on, for this visit.
}

export const soundOn = () => on;

export function setSound(value) {
  on = value;
  try {
    localStorage.setItem(KEY, on ? "on" : "off");
  } catch {
    // Only for this visit, then.
  }
  if (on) {
    wake();
    whenAwake(S.pick);
  } else drop();
}

// ---------- Audio

let ac = null;
let out, wet, noise;
/** The page was out of sight. An iPhone may then say its audio runs and play nothing, so it is made again. */
let away = false;

/** On an iPhone, "playback" is heard in silent mode too, but stops other apps' music. */
function treatAs(type) {
  try {
    if (navigator.audioSession) navigator.audioSession.type = type;
  } catch {
    // Then silent mode mutes it.
  }
}

function drop() {
  treatAs("auto");
  ac?.close().catch(() => {});
  ac = null;
}

/** Browsers only allow this during a gesture. */
function wake() {
  if (!on) return;
  if (ac) {
    if (ac.state !== "running") ac.resume().catch(() => {});
    return;
  }
  treatAs("playback");
  try {
    ac = new AudioContext();
    const press = ac.createDynamicsCompressor();
    press.threshold.value = -14;
    press.connect(ac.destination);
    out = ac.createGain();
    out.gain.value = 1;
    out.connect(press);

    noise = ac.createBuffer(1, ac.sampleRate, ac.sampleRate);
    const data = noise.getChannelData(0);
    for (let i = 0; i < data.length; i++) data[i] = Math.random() * 2 - 1;

    // A small room, so that nothing sounds dry.
    const echo = ac.createBuffer(2, ac.sampleRate * 1.1, ac.sampleRate);
    for (let c = 0; c < 2; c++) {
      const d = echo.getChannelData(c);
      for (let i = 0; i < d.length; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / d.length) ** 4;
    }
    const room = ac.createConvolver();
    room.buffer = echo;
    room.connect(press);
    wet = ac.createGain();
    wet.gain.value = 0.2;
    wet.connect(room);
  } catch {
    ac = null;
    treatAs("auto");
  }
}

/** Sounds made while asleep would pile up and all play on waking, so only the waking gesture's own may wait. */
function whenAwake(play) {
  if (!on || !ac) return;
  if (ac.state === "running") return play();
  const asked = performance.now();
  ac.resume().then(() => performance.now() - asked < 300 && play(), () => {});
}

for (const name of ["pointerup", "touchend", "click", "keydown"]) {
  addEventListener(
    name,
    () => {
      if (away && ac) drop();
      away = false;
      wake();
    },
    true,
  );
}
document.addEventListener("visibilitychange", () => {
  if (document.hidden) {
    away = true;
    treatAs("auto");
    ac?.suspend().catch(() => {});
  } else ac?.resume().catch(() => {});
});

/** Another player's moves are quieter. */
let loud = 1;

function join(gain) {
  gain.connect(out);
  gain.connect(wet);
}

function tone(f, len = 0.12, vol = 0.2, type = "sine", to = f, at = 0) {
  const t = ac.currentTime + at;
  const o = ac.createOscillator();
  const g = ac.createGain();
  o.type = type;
  o.frequency.setValueAtTime(f, t);
  o.frequency.exponentialRampToValueAtTime(to, t + len);
  g.gain.setValueAtTime(0.0001, t);
  g.gain.exponentialRampToValueAtTime(vol * loud, t + 0.005);
  g.gain.exponentialRampToValueAtTime(0.0001, t + len);
  o.connect(g);
  join(g);
  o.start(t);
  o.stop(t + len + 0.02);
}

function hiss(f, len = 0.05, vol = 0.25, to = f, q = 1.1, at = 0) {
  const t = ac.currentTime + at;
  const s = ac.createBufferSource();
  const b = ac.createBiquadFilter();
  const g = ac.createGain();
  s.buffer = noise;
  s.loop = true;
  b.type = "bandpass";
  b.Q.value = q;
  b.frequency.setValueAtTime(f, t);
  b.frequency.exponentialRampToValueAtTime(to, t + len);
  g.gain.setValueAtTime(vol * loud, t);
  g.gain.exponentialRampToValueAtTime(0.0001, t + len);
  s.connect(b);
  b.connect(g);
  join(g);
  s.start(t, Math.random() * 0.5);
  s.stop(t + len);
}

function bell(f, len, vol, at = 0) {
  tone(f, len, vol, "sine", f, at);
  tone(f * 2.76, len * 0.35, vol * 0.3, "sine", f * 2.76, at);
  tone(f * 5.4, len * 0.12, vol * 0.16, "sine", f * 5.4, at);
}

/** D major pentatonic, climbing: any two notes sound good together. */
const SCALE = [0, 2, 4, 7, 9];
const note = (i) => 293.7 * 2 ** ((SCALE[i % 5] + 12 * Math.floor(i / 5)) / 12);

/** Every sound by name, so that any of them can become a recording later. */
const S = {
  tap: () => {
    hiss(3600, 0.025, 0.4);
    tone(660, 0.06, 0.14);
  },
  pick: (i = 0) => {
    hiss(3000, 0.03, 0.35);
    bell(note(5 + (i % 8)), 0.3, 0.18, 0.01);
  },
  go: () => {
    tone(170, 0.14, 0.5, "sine", 70);
    [3, 5, 8].forEach((n, k) => bell(note(n), 0.3, 0.1, k * 0.05));
  },
  deal: (count) => {
    const n = Math.min(count, 14);
    for (let i = 0; i < n; i++) hiss(2300 + i * 90, 0.05, 0.22, 1100, 1.1, i * 0.032);
    tone(150, 0.09, 0.28, "sine", 80, n * 0.032 + 0.1);
  },
  // The second card answers the first.
  flip: (second) => {
    hiss(second ? 3700 : 2900, 0.035, 0.75, 5200, 0.9);
    hiss(1100, 0.03, 0.45, 600, 1, 0.025);
    tone(note(second ? 4 : 2), 0.07, 0.11, "triangle", note(second ? 4 : 2), 0.015);
  },
  /** One step up the scale for each match in a row, with more notes and more bass. */
  match: (streak) => {
    const step = Math.min(streak - 1, 8);
    const notes = [0, 2, 4, ...(streak > 1 ? [5] : []), ...(streak > 3 ? [7] : [])];
    tone(150 + step * 6, 0.24 + step * 0.02, 0.5 + step * 0.04, "sine", 45);
    hiss(900, 0.09, 0.35, 260, 0.6);
    notes.forEach((n, k) => bell(note(4 + step + n), 0.45, 0.13, 0.03 + k * 0.055));
    if (streak > 2) hiss(5000, 0.35, 0.05 + step * 0.008, 9500, 0.8, 0.12);
    if (streak > 4) [0, 2, 4].forEach((n) => tone(note(n + step), 0.7, 0.05, "sawtooth", note(n + step), 0.06));
  },
  coin: (streak) => bell(note(9 + Math.min(streak, 6)), 0.28, 0.15),
  // Most tries miss, so it is a shrug and not a punishment.
  miss: () => {
    tone(233, 0.13, 0.13, "triangle", 208);
    tone(185, 0.22, 0.14, "triangle", 139, 0.12);
  },
  turn: () => {
    hiss(1200, 0.16, 0.16, 4200, 0.8);
    bell(note(5), 0.4, 0.1, 0.05);
    bell(note(7), 0.55, 0.1, 0.14);
  },
  peek: () => {
    [9, 11, 12, 14].forEach((n, k) => bell(note(n), 0.6, 0.06, k * 0.07));
    hiss(1800, 0.4, 0.14, 7000, 0.8);
  },
  hide: () => hiss(5000, 0.3, 0.35, 1200, 0.8),
  /** Few pairs left: two heartbeats. */
  beat: () => {
    for (const at of [0, 0.17]) tone(76, 0.16, 0.5 - at, "sine", 42, at);
  },
  /** Fills the time between the last pair and the results. */
  rise: (len) => {
    const n = Math.floor(len / 0.07);
    for (let i = 0; i < n; i++) tone(note(i), 0.12, 0.05 + (0.13 * i) / n, "triangle", note(i), i * 0.07);
    hiss(400, len, 0.1, 6000, 0.8);
  },
  win: () => {
    tone(130, 0.7, 0.8, "sine", 32);
    hiss(700, 0.3, 0.6, 110, 0.5);
    [5, 7, 9, 10, 12, 14, 15].forEach((n, k) => bell(note(n), 0.9, 0.14, k * 0.075));
    [0, 2, 4].forEach((n) => {
      tone(note(n), 0.5, 0.07, "sawtooth", note(n), 0.02);
      tone(note(n), 1.6, 0.1, "triangle", note(n), 0.53);
    });
    hiss(6000, 1.1, 0.08, 9500, 0.7, 0.3);
  },
  /** The win, and then higher. */
  record: () => {
    S.win();
    [10, 12, 14, 15, 17, 19, 20].forEach((n, k) => bell(note(n), 0.8, 0.1, 0.75 + k * 0.07));
    tone(110, 0.6, 0.6, "sine", 36, 0.75);
    [2, 5, 7].forEach((n) => tone(note(n), 1.4, 0.08, "triangle", note(n), 1.25));
  },
  /** Two equal answers, then together. */
  draw: () => {
    bell(note(5), 0.4, 0.14);
    bell(note(7), 0.4, 0.14, 0.18);
    [5, 7, 9].forEach((n) => bell(note(n), 0.8, 0.1, 0.4));
    tone(130, 0.3, 0.4, "sine", 60, 0.4);
  },
  /** 3, 2, 1, and then `go`. */
  tick: (left) => {
    tone(note(8 - left * 2), 0.09, 0.2, "square", note(8 - left * 2) * 0.8);
    hiss(3200, 0.02, 0.3);
  },
  loss: () => {
    [7, 5, 4, 5].forEach((n, k) => tone(note(n), k === 3 ? 0.6 : 0.2, 0.13, "triangle", note(n), k * 0.16));
  },
};

function play(name, value, mine = true) {
  whenAwake(() => {
    loud = mine ? 1 : 0.45;
    S[name](value);
    loud = 1;
  });
}

// ---------- Vibration (Android; iPhones have none for pages)

function buzz(pattern) {
  if (calm.matches || !navigator.userActivation?.hasBeenActive) return;
  try {
    navigator.vibrate?.(pattern);
  } catch {
    // No matter.
  }
}

// ---------- Particles: flat colours and black outlines, like the rest of the game

const COLORS = ["#facc15", "#ffffff", "#4ade80", "#ff8fab", "#7cc6ff"];
const GOLD = ["#facc15", "#ffffff", "#ffd60a"];
let canvas, pen;
let bits = [];
let frame = 0;
let last = 0;

function sizeCanvas() {
  const ratio = Math.min(2, devicePixelRatio || 1);
  canvas.width = innerWidth * ratio;
  canvas.height = innerHeight * ratio;
  pen.setTransform(ratio, 0, 0, ratio, 0, 0);
}

function add(bit) {
  // A page out of sight draws nothing, so they would pile up.
  if (document.hidden) return;
  if (!canvas) {
    canvas = document.createElement("canvas");
    canvas.className = "effects";
    canvas.setAttribute("aria-hidden", "true");
    document.body.append(canvas);
    pen = canvas.getContext("2d");
    sizeCanvas();
    addEventListener("resize", sizeCanvas);
  }
  bits.push({ vx: 0, vy: 0, angle: 0, spin: 0, ...bit });
  if (!frame) {
    last = performance.now();
    frame = requestAnimationFrame(draw);
  }
}

function burst(x, y, count, colors, power) {
  if (calm.matches) return;
  for (let i = 0; i < count; i++) {
    const a = Math.random() * 6.283;
    const v = power * (0.3 + Math.random());
    const life = 0.45 + Math.random() * 0.45;
    add({
      kind: i % 3 ? "square" : "star",
      x,
      y,
      vx: Math.cos(a) * v,
      vy: Math.sin(a) * v - power * 0.35,
      color: colors[i % colors.length],
      size: 6 + Math.random() * 7,
      life,
      full: life,
      angle: a,
      spin: (Math.random() - 0.5) * 14,
      pull: 900,
    });
  }
}

function ring(x, y, size) {
  if (!calm.matches) add({ kind: "ring", x, y, size, life: 0.4, full: 0.4 });
}

/** From both lower corners, and falling slowly. */
function confetti(count) {
  if (calm.matches) return;
  const reach = Math.min(1100, innerHeight * 1.25);
  for (let i = 0; i < count; i++) {
    const left = i % 2;
    const life = 2.2 + Math.random();
    add({
      kind: i % 5 ? "square" : "star",
      x: left ? -10 : innerWidth + 10,
      y: innerHeight * 0.8,
      vx: (left ? 1 : -1) * Math.random() * Math.max(500, innerWidth * 0.95),
      vy: -reach * (0.45 + Math.random() * 0.75),
      color: COLORS[i % COLORS.length],
      size: 9 + Math.random() * 9,
      life,
      full: life,
      angle: Math.random() * 6,
      spin: (Math.random() - 0.5) * 12,
      pull: 900,
      paper: true,
    });
  }
}

/** Flies to the score. Always lands, unless motion is reduced. */
function star(from, to, landed) {
  if (calm.matches || document.hidden) return landed();
  add({ kind: "star", x: from.x, y: from.y, from, to, color: GOLD[0], size: 20, life: 0.42, full: 0.42, spin: 9, landed });
}

function trace({ kind, size }) {
  pen.beginPath();
  if (kind === "square") return pen.rect(-size / 2, -size / 2, size, size);
  for (let i = 0; i < 10; i++) {
    const r = i % 2 ? size * 0.32 : size * 0.75;
    pen.lineTo(Math.sin((i * Math.PI) / 5) * r, -Math.cos((i * Math.PI) / 5) * r);
  }
  pen.closePath();
}

function draw(now) {
  const dt = Math.min(0.05, (now - last) / 1000);
  last = now;
  pen.clearRect(0, 0, innerWidth, innerHeight);
  const landed = [];
  bits = bits.filter((b) => {
    b.life -= dt;
    if (b.life <= 0 && b.landed) landed.push(b.landed);
    return b.life > 0;
  });

  pen.lineJoin = "round";
  for (const b of bits) {
    const left = b.life / b.full;
    if (b.kind === "ring") {
      const r = b.size * (1 - 0.7 * left ** 3);
      pen.beginPath();
      pen.arc(b.x, b.y, r, 0, 7);
      pen.lineWidth = 14 * left + 3;
      pen.strokeStyle = "#111";
      pen.stroke();
      pen.lineWidth = 14 * left;
      pen.strokeStyle = GOLD[0];
      pen.stroke();
      continue;
    }
    if (b.to) {
      const p = 1 - left;
      const e = p * p * (3 - 2 * p);
      b.x = b.from.x + (b.to.x - b.from.x) * e;
      b.y = b.from.y + (b.to.y - b.from.y) * e - Math.sin(Math.PI * p) * 70;
    } else {
      b.vy += b.pull * dt;
      if (b.paper) {
        b.vx *= 1 - 1.3 * dt;
        b.vy = Math.min(b.vy, 260);
      }
      b.x += b.vx * dt;
      b.y += b.vy * dt;
    }
    b.angle += b.spin * dt;

    // They shrink away. Fading would make the outlines look dirty.
    const scale = b.to ? 1 : Math.min(1, left * 2.5);
    pen.save();
    pen.translate(b.x, b.y);
    pen.rotate(b.angle);
    pen.scale(scale, scale * (b.paper ? Math.cos(b.angle * 1.7) : 1));
    trace(b);
    pen.fillStyle = b.color;
    pen.fill();
    pen.lineWidth = 2;
    pen.strokeStyle = "#111";
    pen.stroke();
    pen.restore();
  }

  frame = bits.length ? requestAnimationFrame(draw) : 0;
  for (const land of landed) land();
}

// ---------- Motion
// Only `translate`, `scale` and `rotate`: they add to the `transform` that the stylesheets use.

const SPRING = "cubic-bezier(.3, 1.6, .5, 1)";

function move(element, frames, duration, delay = 0, easing = "ease-out") {
  if (element && !calm.matches) element.animate(frames, { duration, delay, easing });
}

function shake(element, by, duration = 320) {
  move(element, [0, -1, 1, -0.7, 0.5, -0.3, 0].map((k) => ({ translate: `${k * by}px 0` })), duration, 0, "linear");
}

const board = () => document.querySelector(".board-cards");
const cardAt = (position) => board()?.children[position];

function center(element) {
  const { left, top, width, height } = element.getBoundingClientRect();
  return { x: left + width / 2, y: top + height / 2, width };
}

/** A word on the board, for matches in a row. */
function shout(text, streak) {
  const home = board()?.parentElement;
  if (!home) return;
  home.querySelector(".shout")?.remove();
  const word = document.createElement("span");
  word.className = "shout";
  word.style.setProperty("--big", Math.min(streak, 6));
  word.textContent = text;
  word.setAttribute("aria-hidden", "true");
  home.append(word);
  setTimeout(() => word.remove(), 1000);
}

/** What waits for its moment. A new deal or another screen drops it. */
let waiting = [];
function later(ms, run) {
  waiting.push(setTimeout(run, ms));
}
export function forget() {
  waiting.forEach(clearTimeout);
  waiting = [];
}

// ---------- The moments of a game

export function deal(cards) {
  forget();
  play("deal", cards);
}

export function flip(position, second, mine) {
  // The wave is only for all the cards at once.
  board()?.removeAttribute("data-wave");
  play("flip", second, mine);
  if (mine) buzz(6);
  move(cardAt(position), [{ scale: 1 }, { scale: 1.1, translate: "0 -7px", offset: 0.4 }, { scale: 0.97, offset: 0.75 }, { scale: 1 }], 260);
}

export function match(a, b, streak, left, mine) {
  // Just after the second card shows its face.
  later(110, () => {
    play("match", streak, mine);
    if (mine) buzz(streak > 2 ? [18, 30, 18 + Math.min(streak, 6) * 6] : 22);

    const cards = [cardAt(a), cardAt(b)].filter(Boolean);
    const places = cards.map(center);
    const score = document.querySelector("[data-score]");
    const goal = score && center(score);
    const big = Math.min(streak - 1, 5);
    cards.forEach((card, i) => {
      const { x, y, width } = places[i];
      move(card, [{ scale: 1 }, { scale: 1.26 + big * 0.03, offset: 0.3 }, { scale: 0.9, offset: 0.65 }, { scale: 1 }], 480);
      ring(x, y, width * (0.75 + big * 0.08));
      burst(x, y, mine ? 9 + big * 5 : 6, streak > 2 ? COLORS : GOLD, 230 + big * 45);
      if (goal) {
        star(places[i], goal, () => {
          if (i === 0) return;
          play("coin", streak, mine);
          move(score, [{ scale: 1 }, { scale: 1.45 }, { scale: 1 }], 280, 0, SPRING);
        });
      }
    });
    if (streak > 1) shout(streak === 2 ? "Boa!" : `${streak} seguidas!`, streak);
    if (streak > 2) shake(board(), 2 + big * 1.4);
  });

  if (left === 0) {
    later(330, () => play("rise", 0.8));
  } else if (left <= 3) {
    later(620, () => {
      play("beat");
      for (const card of document.querySelectorAll('.card[data-flipped="false"]')) {
        move(card, [{ scale: 1 }, { scale: 1.06 }, { scale: 1 }, { scale: 1.04 }, { scale: 1 }], 420);
      }
    });
  }
}

export function miss(a, b, mine) {
  later(190, () => {
    play("miss", 0, mine);
    if (mine) buzz([12, 40, 12]);
    for (const position of [a, b]) shake(cardAt(position), 6);
  });
}

/** `soon`: right after a miss, which goes first. */
export function turn(soon) {
  later(soon ? 520 : 0, () => {
    play("turn");
    move(document.querySelector('.player[data-active="true"]'), [{ scale: 1 }, { scale: 1.09, rotate: "-1.5deg" }, { scale: 1 }], 380, 0, SPRING);
  });
}

function wave(sound) {
  const cards = board();
  if (cards) cards.dataset.wave = "";
  later(700, () => cards?.removeAttribute("data-wave"));
  play(sound);
}
export const peek = () => wave("peek");
export const hide = () => wave("hide");

/** Seconds left before a race. */
export function countdown(left) {
  if (left > 0) play("tick", left);
  else {
    play("go");
    buzz(25);
  }
  move(document.querySelector(".countdown-number"), [{ scale: 1.8 }, { scale: 1 }], 320, 0, SPRING);
}

export function outcome(name) {
  forget();
  play(name);
  if (name === "loss") return;
  if (name === "draw") {
    buzz([20, 60, 20]);
    return burst(innerWidth / 2, innerHeight * 0.25, 24, COLORS, 420);
  }
  buzz([30, 40, 30, 40, 90]);
  confetti(110);
  later(750, () => confetti(name === "record" ? 120 : 50));
  if (name === "record") later(1500, () => confetti(90));
}

// ---------- Buttons. Cards have their own sound.

addEventListener(
  "click",
  ({ target }) => {
    const button = target.closest?.("button");
    if (!button || button.disabled || button.matches(".card, [data-silent]")) return;
    if (button.matches(".theme-button")) {
      play("pick", [...button.parentElement.children].indexOf(button));
      // The theme's cards are on the page by the next frame.
      requestAnimationFrame(() =>
        document
          .querySelectorAll(".fan .face")
          .forEach((face, i) => move(face, [{ translate: "0 50px", scale: 0.7 }, { translate: "0 0", scale: 1 }], 380, i * 30, SPRING)),
      );
    } else play(button.matches(".btn-main") ? "go" : "tap");
    buzz(8);
  },
  true,
);
