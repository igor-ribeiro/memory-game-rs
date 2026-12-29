# Jogo da Memória pictures for ribeirolabs.games

Drawn by `design/draw.mjs`, with the game's own cards and screenshots of it. The same script draws `public/icons/*.png` (from `favicon.svg`, which is written by hand) and `public/link-preview.png`.

Only Animais and Cores appear, because the other themes show characters and logos that belong to other people.

## Files

They go in `src/assets/jogos/jogo-da-memoria/` of the site, as they are.

| File | Size | Use | Alt text (pt) | Alt text (en) |
| --- | --- | --- | --- | --- |
| `icone.png` | 192 × 192 | Icon. The site rounds the corners | | |
| `1.webp` | 1280 × 800 | Cover | O nome do jogo com cartas de bichos em volta | The game’s name with animal cards around it |
| `2.webp` | 1280 × 800 | Beside "Como se joga" | Partida com três jogadores e seis pares achados | A game with three players and six pairs found |
| `3.webp` | 1280 × 800 | Gallery | Três celulares: a escolha do tema, a partida e o resultado | Three phones: choosing a theme, the game and the result |
| `preview.webp`, `preview-en.webp` | 1200 × 630 | Link preview of the game's page, one per language | (from the site) | (from the site) |
| `tela.webp` | 1560 × 1070 | Home page cover: the screen, transparent | (empty) | (empty) |
| `peca-raposa.webp`, `peca-leao.webp` | 383 × 385 | Home page cover: loose cards | (empty) | (empty) |

`tela` and `peca-*` already have their shadows and are not tilted: the site tilts and moves them. They don't go through the site's `art/capas.mjs`.

`preview` and `preview-en` come from the site's `art/previews.mjs`, with the entries below in place. The rest comes from this repository.

## Draw them again

With the game running (`make dev-game`), and Playwright and sharp outside this repository, so its packages stay as they are:

```sh
npm install --prefix /tmp/draw playwright sharp
/tmp/draw/node_modules/.bin/playwright install chromium
NODE_PATH=/tmp/draw/node_modules node design/draw.mjs
```

`GAME=http://...` draws from another address. The matches in the screenshots are made up in the script and opened as saved games, so no one has to play them.

## Entries for the site

Tested in a copy of the site at `ecbe911`. The typeface is new there: `npm install @fontsource/inter`, and `@import '@fontsource/inter/latin-900.css';` in `src/styles/global.css`.

`src/data/covers.ts`:

```ts
import jogoDaMemoriaScreen from '../assets/jogos/jogo-da-memoria/tela.webp';
import raposaCarta from '../assets/jogos/jogo-da-memoria/peca-raposa.webp';
import leaoCarta from '../assets/jogos/jogo-da-memoria/peca-leao.webp';

  'jogo-da-memoria': {
    screen: jogoDaMemoriaScreen,
    pieces: [
      { src: leaoCarta, x: 1385, y: 185, turn: 11 },
      { src: raposaCarta, x: 215, y: 845, turn: -13 },
      { src: raposaCarta, x: 400, y: 900, turn: 8 },
    ],
  },
```

`src/data/games.ts`:

```ts
import jogoDaMemoriaIcon from '../assets/jogos/jogo-da-memoria/icone.png';
import jogoDaMemoriaPreview from '../assets/jogos/jogo-da-memoria/preview.webp';
import jogoDaMemoriaPreviewEn from '../assets/jogos/jogo-da-memoria/preview-en.webp';
import jogoDaMemoria1 from '../assets/jogos/jogo-da-memoria/1.webp';
import jogoDaMemoria2 from '../assets/jogos/jogo-da-memoria/2.webp';
import jogoDaMemoria3 from '../assets/jogos/jogo-da-memoria/3.webp';

  {
    slug: 'jogo-da-memoria',
    name: 'Jogo da Memória',
    url: 'https://igor-ribeiro.github.io/memory-game-rs/',
    online: true,
    icon: jogoDaMemoriaIcon,
    cover: covers['jogo-da-memoria'],
    shots: [jogoDaMemoria1, jogoDaMemoria2, jogoDaMemoria3],
    lettering: { font: "'Inter', 'Arial Black', sans-serif", weight: 900, scale: 0.84 },
    colors: { main: '#128A43', band: '#0F6B35', ink: '#FFFFFF', soft: '#D3F8E0', button: '#FACC15', buttonInk: '#111111' },
    pt: {
      tagline: 'Ache os pares antes de todo mundo.',
      description: 'Vire duas cartas por vez e lembre onde cada uma está. Jogue sozinho, passando o aparelho ou online com até três amigos, por pontos ou contra o relógio.',
      players: '1 a 4 jogadores',
      screen: 'Celular, tablet ou computador',
      language: 'Português e inglês',
      steps: [
        { title: 'Escolha o tema', text: 'Ele decide as figuras e quantos pares há na mesa.' },
        { title: 'Vire duas cartas', text: 'Se forem iguais, o par é seu e você joga de novo.' },
        { title: 'Guarde na memória', text: 'Se forem diferentes, elas viram de volta e a vez passa.' },
      ],
      alts: [
        'O nome do jogo com cartas de bichos em volta',
        'Partida com três jogadores e seis pares achados',
        'Três celulares: a escolha do tema, a partida e o resultado',
      ],
      preview: jogoDaMemoriaPreview,
    },
    en: {
      tagline: 'Find the pairs before everyone else.',
      description: 'Turn two cards at a time and remember where each one is. Play alone, passing the device around or online with up to three friends, for points or against the clock.',
      players: '1 to 4 players',
      screen: 'Phone, tablet or computer',
      language: 'Portuguese and English',
      steps: [
        { title: 'Pick a theme', text: 'It decides the pictures and how many pairs are on the table.' },
        { title: 'Turn two cards', text: 'If they match, the pair is yours and you go again.' },
        { title: 'Remember them', text: 'If they don’t, they turn back and the turn passes.' },
      ],
      alts: [
        'The game’s name with animal cards around it',
        'A game with three players and six pairs found',
        'Three phones: choosing a theme, the game and the result',
      ],
      preview: jogoDaMemoriaPreviewEn,
    },
  },
```

The game goes after Pedrito here, but any place works. `name` is one for both languages on the site, so the English page also says "Jogo da Memória".

## The site's own link preview

`src/assets/preview.webp` has places for six covers, and this is the seventh game. In `homeStyle` of `art/previews.mjs`, these replace the lines for covers 4, 5 and 6. Then run `node art/previews.mjs inicio`.

```css
.cover:nth-of-type(n + 4) { width: 330px; z-index: 1; }
.cover:nth-of-type(4) { left: 290px; top: 176px; --side: 1; }
.cover:nth-of-type(5) { left: 580px; top: 176px; --side: -1; }
.cover:nth-of-type(6) { left: 0; top: 172px; --side: 1; }
.cover:nth-of-type(7) { left: 870px; top: 172px; --side: -1; }
```
