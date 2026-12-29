.PHONY: build deploy js test dev-all dev-game dev-css dev-frontend dev-server dev-admin

TAILWIND = npx tailwindcss --postcss -c ./tailwind.config.js -i ./input.scss -o ./.css/output.css

PUBLIC_URL = /memory-game-rs/
DIST = dist

# The multiplayer client that src/online.rs imports
JS = npx esbuild @ribeirolabs/multiplayer/client --bundle --minify --format=esm --outfile=.js/multiplayer.js --log-level=warning

build: js
	NODE_ENV=production $(TAILWIND) --minify
	trunk build --release --public-url $(PUBLIC_URL) --dist $(DIST)

# https://memory.ribeirolabs.games, with the online rooms. Needs Node 22.19 or newer and `wrangler login`.
# Pushing to main only updates the copy on GitHub Pages
deploy:
	ONLINE_SERVER=https://memory.ribeirolabs.games $(MAKE) build PUBLIC_URL=/ DIST=server/site
	cd server && node_modules/.bin/wrangler deploy

js:
	$(JS)

test: js
	cargo test --workspace

# All dev targets are long-running watchers, so run them in parallel
dev-all:
	$(MAKE) -j4 dev-css dev-frontend dev-server dev-admin

dev-game:
	$(MAKE) -j2 dev-css dev-frontend

dev-css:
	$(TAILWIND) -w

dev-frontend: js
	ONLINE_SERVER=http://localhost:8791 trunk --config Trunk.dev.toml serve --port 8080

# The online rooms, on this computer. Needs Node 22.19 or newer
dev-server:
	cd server && pnpm run dev

dev-admin:
	cd admin && pnpm run dev
