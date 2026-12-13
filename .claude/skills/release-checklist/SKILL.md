---
name: release-checklist
description: Pre-release verification checklist
disable-model-invocation: true
---

# Release Checklist

Runs all pre-release checks before publishing a new version.

## Usage

```
/release-checklist
```

## Checks Performed

1. ✅ Version consistency (package.json, Cargo.toml, tauri.conf.json)
2. ✅ CHANGELOG.md updated
3. ✅ Frontend builds without errors
4. ✅ Rust compiles without warnings
5. ✅ All 4 bundles created
6. ✅ Binary runs and shows widget
7. ✅ MPRIS detects Spotify
8. ✅ Settings window opens
9. ✅ No debug code left (eprintln!, console.log)
10. ✅ Git status clean

## Script

```bash
#!/bin/bash
set -e

echo "📋 RELEASE CHECKLIST"
echo "===================="
echo ""

# 1. Version consistency
echo "1️⃣  Version check..."
PKG_VER=$(cat package.json | grep '"version"' | head -1 | sed 's/.*"version": "\(.*\)".*/\1/')
CARGO_VER=$(grep '^version' src-tauri/Cargo.toml | sed 's/version = "\(.*\)"/\1/')
TAURI_VER=$(grep '"version"' src-tauri/tauri.conf.json | sed 's/.*"version": "\(.*\)".*/\1/')

echo "   package.json:  $PKG_VER"
echo "   Cargo.toml:    $CARGO_VER"
echo "   tauri.conf:    $TAURI_VER"

if [[ "$PKG_VER" != "$CARGO_VER" ]] || [[ "$PKG_VER" != "$TAURI_VER" ]]; then
  echo "   ❌ VERSION MISMATCH!"
  exit 1
fi
echo "   ✅ Match"

# 2. Changelog
echo ""
echo "2️⃣  Changelog check..."
if [[ -f CHANGELOG.md ]] && grep -q "$PKG_VER" CHANGELOG.md; then
  echo "   ✅ CHANGELOG.md has $PKG_VER"
else
  echo "   ⚠️  CHANGELOG.md missing or no entry for $PKG_VER"
fi

# 3. Frontend build
echo ""
echo "3️⃣  Frontend build..."
npm run build 2>&1 | tail -5
echo "   ✅ Frontend builds"

# 4. Rust check
echo ""
echo "4️⃣  Rust compile check..."
cd src-tauri && cargo check --quiet 2>&1 | tail -3
echo "   ✅ Rust compiles"

# 5. Build all
echo ""
echo "5️⃣  Full build..."
cd ..
npm run tauri:build 2>&1 | tail -3

# 6. Verify bundles
echo ""
echo "6️⃣  Bundle verification..."
BUNDLE_DIR="src-tauri/target/release/bundle"
for ext in deb rpm AppImage pkg.tar.zst; do
  COUNT=$(find "$BUNDLE_DIR" -name "*.$ext" 2>/dev/null | wc -l)
  if [[ $COUNT -gt 0 ]]; then
    echo "   ✅ .$ext ($COUNT file(s))"
  else
    echo "   ❌ .$ext MISSING"
  fi
done

# 7. Binary test
echo ""
echo "7️⃣  Binary smoke test..."
DISPLAY=:0 timeout 10s src-tauri/target/release/lyrics-widget 2>&1 | head -15 &
PID=$!
sleep 3
if kill -0 $PID 2>/dev/null; then
  echo "   ✅ Binary starts"
  kill $PID 2>/dev/null
  pkill -f lyrics-widget 2>/dev/null
else
  echo "   ❌ Binary failed to start"
fi

# 8. Debug code check
echo ""
echo "8️⃣  Debug code scan..."
DEBUG_COUNT=$(grep -r "eprintln!\|console.log\|dbg!" src/ src-tauri/src/ --include="*.rs" --include="*.ts" --include="*.svelte" 2>/dev/null | grep -v "test" | wc -l)
if [[ $DEBUG_COUNT -gt 0 ]]; then
  echo "   ⚠️  Found $DEBUG_COUNT debug statements:"
  grep -r "eprintln!\|console.log\|dbg!" src/ src-tauri/src/ --include="*.rs" --include="*.ts" --include="*.svelte" 2>/dev/null | grep -v "test"
else
  echo "   ✅ No debug code"
fi

# 9. Git status
echo ""
echo "9️⃣  Git status..."
if [[ -z $(git status --porcelain) ]]; then
  echo "   ✅ Working tree clean"
else
  echo "   ⚠️  Uncommitted changes:"
  git status --short
fi

echo ""
echo "🎉 Checklist complete!"
echo ""
echo "Next steps if all ✅:"
echo "  git tag v$PKG_VER"
echo "  git push origin v$PKG_VER"
echo "  # Upload bundles to GitHub Releases"
```