#!/bin/bash
# Script to show the Lyrics Widget

# Method 1: Try global shortcut via Tauri (requires app running)
# Method 2: Use dbus to trigger the shortcut (if supported)
# Method 3: Just show instructions

echo "=== Lyrics Widget ==="
echo ""
echo "The widget is running in the background."
echo ""
echo "Ways to open it:"
echo "  1. Press Ctrl+Shift+L (global shortcut)"
echo "  2. Right-click the tray icon (near clock) -> 'Show Widget'"
echo "  3. Right-click the tray icon -> 'Settings'"
echo ""
echo "If you don't see the tray icon:"
echo "  - GNOME: Install 'gnome-shell-extension-appindicator'"
echo "  - KDE: Check System Tray settings"
echo "  - Other: Use a tray manager like 'trayer' or 'stalonetray'"