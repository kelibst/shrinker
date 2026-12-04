#!/usr/bin/env bash
# Build Keli Toolbox.app and a drag-to-Applications disk image (macOS only).
#
#   packaging/macos/build-app.sh <path/to/kelitools-binary> <version>
#
# Writes dist/Keli Toolbox.app and dist/KeliToolbox-<version>-macos.dmg.
# The app has no Dock icon (LSUIElement): it opens a page in the browser,
# which has a Quit button.
set -euo pipefail

BIN="$1"
VERSION="$2"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DIST="$ROOT/dist"
APP="$DIST/Keli Toolbox.app"

rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/kelitools"
chmod 755 "$APP/Contents/MacOS/kelitools"
cp "$ROOT/packaging/icons/kelitools.icns" "$APP/Contents/Resources/kelitools.icns"
sed "s/__VERSION__/$VERSION/g" "$ROOT/packaging/macos/Info.plist" > "$APP/Contents/Info.plist"

# Ad-hoc signature: lets Apple-chip Macs run it; Gatekeeper still asks the first
# time (right-click → Open), because it isn't notarised by Apple.
codesign --force --deep --sign - "$APP"

STAGE="$(mktemp -d)"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
cp "$ROOT/README.md" "$STAGE/README.md"
hdiutil create -volname "Keli Toolbox $VERSION" -srcfolder "$STAGE" -ov -format UDZO "$DIST/KeliToolbox-$VERSION-macos.dmg"
rm -rf "$STAGE"
echo "Built $DIST/KeliToolbox-$VERSION-macos.dmg"
