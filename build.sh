#!/bin/sh
# Builds Money Grove.exe (for .NET Framework 4.8, built into Windows 10 and 11),
# the installer, and update.json for the updater.
# Needs Mono (mcs) and NSIS (makensis).
# Optional: UPDATE_BASE_URL = the https address where the installer will be uploaded.
#   The default is this version's GitHub release: https://github.com/LittleBird319/MoneyGrove/releases/download/vVERSION
set -e
cd "$(dirname "$0")"
SRC=src; [ -d src ] || SRC=.
R=/usr/lib/mono/4.8-api
VERSION=$(sed -n 's/.*VersionNumber = "\([0-9.]*\)".*/\1/p' $SRC/Program.cs)
mkdir -p build dist
mcs -target:winexe -langversion:7 -optimize+ -nowarn:162,429 -nostdlib \
  -r:$R/mscorlib.dll -r:$R/System.dll -r:$R/System.Core.dll -r:$R/System.Windows.Forms.dll \
  -r:$R/System.Drawing.dll -r:$R/Accessibility.dll -r:$R/System.Runtime.Serialization.dll -r:$R/System.Xml.dll -r:$R/System.Security.dll \
  $(for f in sounds/*.wav; do n=$(basename "$f"); printf -- '-resource:%s,MoneyGrove.Sounds.%s ' "$f" "$n"; done) \
  -out:"build/Money Grove.exe" $SRC/*.cs
cp $SRC/App.config "build/Money Grove.exe.config"
[ -f "help/Money Grove Help.html" ] && cp "help/Money Grove Help.html" build/

if command -v makensis >/dev/null 2>&1 && [ -f installer/MoneyGrove.nsi ]; then
  makensis -V2 -DVERSION="$VERSION" -DBUILD="$(pwd)/build" -DOUTDIR="$(pwd)/dist" installer/MoneyGrove.nsi
  SETUP="dist/Money Grove Setup $VERSION.exe"
  echo "Built $SETUP"
  # Release files: GitHub changes spaces in uploaded file names, so the copy that gets attached to the
  # release has none, and update.json points at that copy.
  ASSET="MoneyGrove-Setup-$VERSION.exe"
  cp "$SETUP" "dist/$ASSET"
  SHA=$(sha256sum "dist/$ASSET" | cut -c1-64)
  BASE=${UPDATE_BASE_URL:-https://github.com/LittleBird319/MoneyGrove/releases/download/v$VERSION}
  cat > dist/update.json <<JSON
{
  "Version": "$VERSION",
  "Notes": "See What's new in the Help menu after updating.",
  "InstallerUrl": "$BASE/$ASSET",
  "Sha256": "$SHA"
}
JSON
  echo "Built dist/$ASSET and dist/update.json"
fi
