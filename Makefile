all:
	deno install
	g p -r -k vite || true
	deno task tauri dev
