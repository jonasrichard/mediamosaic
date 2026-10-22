.PHONY: serve

serve:
	caddy run

bun-dev:
	cd app && bun dev --port 3001

dev-server:
	cargo run --package mosaic-server -- --path ${TARGET_DIR}

prod-server:
	target/release/mosaic-server --path ${TARGET_DIR}

build:
	cargo build --release --package mosaic-server
