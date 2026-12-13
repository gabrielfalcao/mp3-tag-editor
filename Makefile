dev:
	deno install
	g p -r -k vite || true
	cargo tauri dev

build:
	cargo tauri build
	# cargo tauri build --target x86_64-unknown-linux-musl
	# cargo tauri build --target aarch64-pc-windows-msvc
	# cargo tauri build --runner cargo-xwin --target x86_64-pc-windows-msvc
