# Fallback for environments without the real `just` command runner.
# NOTE: `uvx just` installs an unrelated Python package — install real just instead:
#   cargo install just   |   brew install just   |   https://github.com/casey/just/releases
# Dev ports: backend http://localhost:8080 (entry) · frontend http://localhost:4321 (vite/HMR assets)

.PHONY: setup dev server queue vite build release test check routes migrate

setup:
	@test -f .env || cp .env.example .env
	@grep -q '^APP_KEY=.\+' .env || cargo run --quiet -- key:generate
	@echo "ready: backend http://localhost:8080 · frontend assets http://localhost:4321"

dev:
	npm run dev

server:
	npm run dev:server

queue:
	npm run dev:queue

vite:
	npm run dev:vite

build:
	npm run build

release:
	cargo build --release

test:
	cargo test
	npm run types:check

check:
	cargo fmt --check
	cargo clippy --all-targets
	npm run check

routes:
	cargo run --quiet -- route:list

migrate:
	cargo run --quiet -- migrate
