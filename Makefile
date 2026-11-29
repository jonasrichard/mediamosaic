.PHONY: serve

serve:
	caddy run

bun-dev:
	cd app && bun dev --port 3001

bun-build:
	cd app && bun run build

dev-server:
	cargo run --package mosaic-server -- --path ${TARGET_DIR}

prod-server:
	target/release/mosaic-server --path ${TARGET_DIR} --static $PWD/app/build

build:
	cargo build --release --package mosaic-server
