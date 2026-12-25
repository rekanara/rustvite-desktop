import path from "node:path"
import tailwindcss from "@tailwindcss/vite"
import react from "@vitejs/plugin-react"
import { tanstackRouter } from "@tanstack/router-plugin/vite"
import { defineConfig } from "vitest/config"

export default defineConfig({
  // tanstackRouter must precede react(): it generates src/routeTree.gen.ts.
  plugins: [tanstackRouter({ target: "react" }), react(), tailwindcss()],
  resolve: {
    alias: { "@": path.resolve(import.meta.dirname, "./src") },
  },
  // Keep Rust compiler errors on screen.
  clearScreen: false,
  server: {
    // Must match devUrl in src-tauri/tauri.conf.json.
    port: 1420,
    strictPort: true,
    watch: { ignored: ["**/src-tauri/**"] },
  },
  // The oldest webviews we support: Safari 15 (macOS 12) and evergreen WebView2.
  build: { target: ["safari15", "chrome111"], chunkSizeWarningLimit: 1000 },
  test: {
    environment: "happy-dom",
    setupFiles: "src/test-setup.ts",
    include: ["src/**/*.test.{ts,tsx}"],
  },
})
