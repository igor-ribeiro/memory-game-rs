// Draws the icons, the link preview and the pictures for ribeirolabs.games, from the running game.
// How to run it: design/site/README.md
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url); // unlike import, it looks in NODE_PATH
const { chromium } = require('playwright');
const sharp = require('sharp');

const GAME = process.env.GAME ?? 'http://localhost:8080/';
const root = new URL('../', import.meta.url);
const read = (path) => readFileSync(new URL(path, root));
const write = (path, data) => writeFileSync(new URL(path, root), data);
const data = (type, bytes) => `data:image/${type};base64,${bytes.toString('base64')}`;
mkdirSync(new URL('design/site/', root), { recursive: true });

const browser = await chromium.launch();

/* ---------- Icons ---------- */

const favicon = read('public/icons/favicon.svg').toString();
/** To the corners, with the cards smaller, for whoever cuts the corners by themselves. */
const square = (scale) => favicon.replace(' rx="14"', '').replace('<g id="cards"', `<g transform="translate(${32 * (1 - scale)} ${32 * (1 - scale)}) scale(${scale})"`);
const icon = (svg, size) => sharp(Buffer.from(svg), { density: 72 * (size / 64) }).resize(size, size).png({ palette: true });

write('public/icons/icon-192.png', await icon(favicon, 192).toBuffer());
write('public/icons/icon-512.png', await icon(favicon, 512).toBuffer());
write('public/icons/apple-touch-icon.png', await icon(square(.88), 180).toBuffer());
// Android may cut everything outside a circle 80% wide.
write('public/icons/icon-maskable-512.png', await icon(square(.74), 512).toBuffer());
write('design/site/icone.png', await icon(square(.88), 192).toBuffer());

/* ---------- The game's own screens ---------- */

const LION = 3, FOX = 9, COW = 13, FROG = 2, OWL = 8, ELEPHANT = 0, MONKEY = 18, DUCK = 16, TIGER = 15, SHEEP = 6;

/**
 * A game as src/storage.rs keeps it. `found` is [value, player] by card, `up` the open cards.
 * If src/game.rs stops accepting it, the screenshot shows the lobby and `play` fails.
 */
function saved({ names, theme = 'animals', pairs = 20, found, up = {}, turn = 0 }) {
  const cards = pairs * 2;
  const deck = Array(cards);
  for (const [card, [value]] of Object.entries(found)) deck[card] = value;
  for (const [card, value] of Object.entries(up)) deck[card] = value;
  const left = Array.from({ length: cards }, (_, i) => i % pairs);
  for (const value of deck) if (value !== undefined) left.splice(left.indexOf(value), 1);
  for (let card = 0; card < cards; card++) deck[card] ??= left.shift();
  const foundBy = Array.from({ length: cards }, (_, card) => found[card]?.[1] ?? null);
  return JSON.stringify({
    version: 1,
    theme,
    old_record: null,
    rules: {
      mode: 'points',
      players: names.map((name, i) => {
        const points = foundBy.filter((by) => by === i).length / 2;
        return { name, points, time: null, attempts: points + 3 };
      }),
      turn,
      shuffles: 0,
      started: true,
      board_done: foundBy.every((by) => by !== null),
      last_guess: null,
      run_started_at: null,
      deck,
      board: { found: foundBy.map((by) => by !== null), guess: Object.keys(up).map(Number), hide_at: null, flashing: false, touched: true },
      found_by: foundBy,
    },
  });
}

/** A screenshot of the game. Only the themes with our own drawings are shown. */
async function shoot({ lang, width, height, scale = 2, game, wait, lobby }) {
  const context = await browser.newContext({ viewport: { width, height }, deviceScaleFactor: scale, locale: lang, reducedMotion: 'reduce' });
  await context.addInitScript((lang) => localStorage.setItem('memory-game:language', lang), lang);
  if (game) await context.addInitScript((game) => localStorage.setItem('memory-game:game', game), game);
  const page = await context.newPage();
  page.on('pageerror', (error) => console.error(error.message));
  await page.goto(GAME);
  await page.locator(wait).first().waitFor();
  if (lobby) await lobby(page);
  await page.addStyleTag({ content: '.theme-row .theme-button:nth-child(n + 3) { display: none }' });
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(800);
  const png = await page.screenshot();
  await context.close();
  return data('png', png);
}

const names = ['Ana', 'Léo', 'Bia'];
const found = {
  1: [LION, 0], 21: [LION, 0], 4: [COW, 1], 26: [COW, 1], 15: [FROG, 0], 33: [FROG, 0],
  17: [ELEPHANT, 2], 38: [ELEPHANT, 2], 10: [MONKEY, 1], 23: [MONKEY, 1], 7: [DUCK, 0], 28: [DUCK, 0],
};
const playing = saved({ names, found, up: { 12: FOX }, turn: 0 });

const phone = { width: 390, height: 844 };
const everyCard = Object.fromEntries(Array.from({ length: 40 }, (_, i) => [i, [i % 20, [0, 1, 0, 2, 0][i % 5]]]));
const screens = async (lang) => ({
  board: await shoot({ lang, width: 1280, height: 800, game: playing, wait: '.board' }),
  phonePlaying: await shoot({ lang, ...phone, game: playing, wait: '.board' }),
  phoneLobby: await shoot({ lang, ...phone, wait: '.lobby', lobby: (page) => page.locator('.lobby-setup .segments button').nth(1).click() }),
  phoneResult: await shoot({ lang, ...phone, game: saved({ names, found: everyCard }), wait: '.results-panel' }),
});
const pt = await screens('pt');
const en = await screens('en');

/* ---------- Pictures made of them ---------- */

const animals = data('jpeg', read('themes/animals/sprite.jpg'));
const pattern = data('svg+xml', read('public/pattern.svg'));
const card = (value, x, y, turn, size = 170) =>
  `<i class="card" style="left:${x}px;top:${y}px;--w:${size}px;rotate:${turn}deg;background-position:${(value * 100) / 19}% 0"></i>`;
const back = (number, x, y, turn, size = 170) => `<i class="card back" style="left:${x}px;top:${y}px;--w:${size}px;rotate:${turn}deg">${number}</i>`;

const css = `
  @import url('https://fonts.googleapis.com/css2?family=Inter:wght@700;900&display=block');
  * { margin: 0; box-sizing: border-box; }
  body { position: relative; overflow: hidden; color: #111; font: 700 28px Inter, sans-serif; }
  .green { background: #86efac url("${pattern}"); }
  h1 { font-weight: 900; letter-spacing: -.045em; line-height: .92; }
  .card { position: absolute; display: grid; place-items: center; width: var(--w); height: var(--w); border: calc(var(--w) * .03) solid #111; border-radius: calc(var(--w) * .13);
    background: #fff url("${animals}") 0 0 / 2000% 100%; box-shadow: calc(var(--w) * .035) calc(var(--w) * .045) 0 #111; font: 900 calc(var(--w) * .4) Inter; }
  .back { background: #bbf7d0; color: #2f6b48; }
  .band { position: absolute; left: 0; width: 100%; border: solid #111; border-width: 5px 0; background: #facc15; box-shadow: inset 0 12px 0 #fde68a, inset 0 -12px 0 #eab308; }
  .screen { position: absolute; border: 5px solid #111; border-radius: 26px; background: #111; box-shadow: 10px 12px 0 #111; }
  .phone { position: absolute; width: 300px; border: 6px solid #111; border-radius: 38px; box-shadow: 8px 10px 0 #111; }
  .layer { position: absolute; }
`;
/** A picture of `width` x `height`, `scale` times as large. */
async function draw(body, { width, height, scale = 1, style = 'class="green"', clear = false }) {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: scale });
  await page.setContent(`<!doctype html><style>${css} body { width: ${width}px; height: ${height}px }</style><body ${style}>${body}`, { waitUntil: 'networkidle' });
  await page.evaluate(() => Promise.all([document.fonts.ready, ...[...document.images].map((image) => image.decode())]));
  if (!(await page.evaluate(async () => (await document.fonts.load('900 20px Inter')).length))) throw new Error('Inter did not load');
  const png = await page.screenshot({ omitBackground: clear });
  await page.close();
  return sharp(png);
}

const preview = await draw(
  `<div class="band" style="top:140px;height:350px"></div>
   <img class="screen" style="width:860px;left:570px;top:62px;transform:perspective(1500px) rotateY(-16deg) rotateX(5deg) rotate(3deg)" src="${pt.board}">
   <h1 style="position:absolute;left:56px;top:222px;font-size:122px">Jogo da<br>Memória</h1>
   ${card(FOX, 60, 68, -8, 128)}${card(FOX, 172, 60, 7, 128)}${card(LION, 1010, 440, 9, 165)}`,
  { width: 1200, height: 630 },
);
write('public/link-preview.png', await preview.png({ palette: true, quality: 90 }).toBuffer());

const site = async (name, image) => write(`design/site/${name}.webp`, await image.webp({ quality: 88, alphaQuality: 95 }).toBuffer());
const big = { width: 1200, height: 750, scale: 1280 / 1200 };

const layer = { style: '', clear: true };
for (const [end, title, { board, phonePlaying, phoneLobby, phoneResult }] of [['', 'Jogo da<br>Memória', pt], ['-en', 'Memory<br>Game', en]]) {
  await site(`1${end}`, await draw(
    `<h1 style="position:absolute;inset:252px 0 auto;font-size:152px;text-align:center">${title}</h1>
     ${card(FOX, 70, 70, -12, 190)}${card(LION, 330, 36, 7)}${back(7, 640, 30, -6)}${card(COW, 905, 62, 12, 195)}
     ${card(FROG, 40, 330, 9, 160)}${card(ELEPHANT, 1010, 318, -8, 165)}
     ${back(12, 95, 545, -8, 165)}${card(MONKEY, 370, 570, 6, 158)}${card(OWL, 655, 575, -7, 158)}${card(FOX, 920, 520, 10, 190)}`,
    big,
  ));
  await site(`2${end}`, sharp(Buffer.from(board.split(',')[1], 'base64')).resize(1280, 800));
  await site(`3${end}`, await draw(
    `<img class="phone" style="left:95px;top:86px;rotate:-6deg" src="${phoneLobby}">
     <img class="phone" style="left:805px;top:86px;rotate:6deg" src="${phoneResult}">
     <img class="phone" style="left:450px;top:42px" src="${phonePlaying}">`,
    big,
  ));
  /* The home page cover: this and the loose cards below, flat and with their shadows, like art/capas.mjs in the site. */
  await site(`tela${end}`, await draw(
    `<div style="padding:120px;filter:drop-shadow(0 44px 36px #0008)"><img style="display:block;width:1320px;height:830px;padding:9px;border:6px solid #111;border-radius:44px;background:#facc15;object-fit:cover" src="${board}"></div>`,
    { width: 1560, height: 1070, ...layer },
  ));
}
for (const [name, value] of [['raposa', FOX], ['leao', LION]]) {
  await site(`peca-${name}`, await draw(`<div style="filter:drop-shadow(0 26px 20px #0008)">${card(value, 80, 80, 0, 215)}</div>`, { width: 383, height: 385, ...layer }));
}

await browser.close();
