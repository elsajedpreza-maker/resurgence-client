# Resurgence Client

A lightweight, ad-free Minecraft launcher. Targets Minecraft **1.21.11** (Java 21).

## Run
    npm install
    npx tauri icon path/to/source.png   # generates required app icons
    npm run tauri dev

## Test
    cd src-tauri && cargo test
    npm run build   # type-check + bundle
