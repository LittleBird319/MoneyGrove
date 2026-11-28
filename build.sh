#!/bin/sh
# Builds Money Grove.exe (for .NET Framework 4.8, built into Windows 10 and 11),
# the installer, and update.json for the updater.
# Needs Mono (mcs) and NSIS (makensis).
# Optional: UPDATE_BASE_URL = the https address where the installer will be uploaded,
#   for example https://github.com/OWNER/money-grove/releases/download/v0.1.1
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

if command -v makensis >/dev/null 2>&1 && [ -f installer/MoneyGrove.nsi ]; then
  makensis -V2 -DVERSION="$VERSION" -DBUILD="$(pwd)/build" -DOUTDIR="$(pwd)/dist" installer/MoneyGrove.nsi
  SETUP="dist/Money Grove Setup $VERSION.exe"
  echo "Built $SETUP"
  # update.json is only needed once updates are turned on (Updater.Enabled) and an upload address is chosen.
  [ -n "$UPDATE_BASE_URL" ] || exit 0
  SHA=$(sha256sum "$SETUP" | cut -c1-64)
  BASE=${UPDATE_BASE_URL:-https://REPLACE-WITH-UPLOAD-ADDRESS}
  NAME=$(echo "Money Grove Setup $VERSION.exe" | sed 's/ /%20/g')
  cat > dist/update.json <<JSON
{
  "Version": "$VERSION",
  "Notes": "See What's new in the Help menu after updating.",
  "InstallerUrl": "$BASE/$NAME",
  "Sha256": "$SHA"
}
JSON
  echo "Built dist/update.json"
fi
