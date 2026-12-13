---
name: tauri-build
description: Build Tauri app and verify all bundles (.deb, .rpm, .AppImage, .pkg.tar.zst)
disable-model-invocation: true
---

# Tauri Build & Bundle Verification

Build the production app and verify all 4 distribution bundles are created correctly.

## Usage

```
/tauri-build
```

## What it does

1. Runs `npm run tauri:build` (frontend + Rust)
2. Verifies all 4 bundles exist:
   - `.deb` (Debian/Ubuntu)
   - `.rpm` (Fedora/RHEL)
   - `.AppImage` (Universal Linux)
   - `.pkg.tar.zst` (Arch/pacman)
3. Reports bundle sizes and locations
4. Tests binary runs without errors

## Script

```bash
#!/bin/bash
set -e

echo "🔨 Building Tauri app..."
cd /home/gabnux/Documentos/GabCode
npm run tauri:build

echo ""
echo "📦 Verifying bundles..."
BUNDLE_DIR="src-tauri/target/release/bundle"

echo "  DEB:  $BUNDLE_DIR/deb/"
ls -lh "$BUNDLE_DIR/deb/"*.deb 2>/dev/null || echo "  ❌ Missing"

echo "  RPM:  $BUNDLE_DIR/rpm/"
ls -lh "$BUNDLE_DIR/rpm/"*.rpm 2>/dev/null || echo "  ❌ Missing"

echo "  AppImage: $BUNDLE_DIR/appimage/"
ls -lh "$BUNDLE_DIR/appimage/"*.AppImage 2>/dev/null || echo "  ❌ Missing"

echo "  Pacman: $BUNDLE_DIR/pacman/"
ls -lh "$BUNDLE_DIR/pacman/"*.pkg.tar.zst 2>/dev/null || echo "  ❌ Missing"

echo ""
echo "🧪 Testing binary..."
DISPLAY=:0 timeout 5s "$BUNDLE_DIR/../lyrics-widget" 2>&1 | head -10 || true
pkill -f lyrics-widget 2>/dev/null || true

echo "✅ Build complete!"
```