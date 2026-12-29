# Jogo da Memória pictures for ribeirolabs.games

Drawn by `design/draw.mjs`, with the game's own cards and screenshots of it. The same script draws `public/icons/*.png` (from `favicon.svg`, which is written by hand) and `public/link-preview.png`.

Only Animais and Cores appear, because the other themes show characters and logos that belong to other people.

## Files

They go in `src/assets/jogos/jogo-da-memoria/` of the site, as they are. `1`, `2`, `3` and `tela` also have a version for the English pages, ending in `-en`.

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

They are in the site, in `src/data/games.ts` and `src/data/covers.ts`. The `en` texts there also replace the name, the cover and the pictures.
