# NV Control — convenience targets
.PHONY: dev ui build test check install-helper-policy

dev:            ## Run the full app with hot reload
	cd ui && npx tauri dev

ui:             ## UI only in a browser with the mock backend
	cd ui && npm run dev

build:          ## Release bundles (rpm/deb/AppImage) in src-tauri/target/release/bundle
	cd ui && npx tauri build

test:
	cargo test --manifest-path src-tauri/Cargo.toml
	cd ui && npm run check

check:
	cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
	cd ui && npm run check && npm run build
