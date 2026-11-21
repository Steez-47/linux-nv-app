# NV Control — convenience targets (run from repo root)
TAURI := ui/node_modules/.bin/tauri
.PHONY: dev ui build test check

dev:            ## Full app with hot reload (also builds the launcher + pkexec helper)
	cargo build --manifest-path src-tauri/Cargo.toml --bins
	$(TAURI) dev

ui:             ## UI only in a browser with the mock backend
	cd ui && npm run dev

build:          ## Release bundles (rpm/deb/AppImage) in src-tauri/target/release/bundle
	$(TAURI) build

test:
	cargo test --manifest-path src-tauri/Cargo.toml
	cd ui && npm run check

check:
	cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
	cd ui && npm run check && npm run build
