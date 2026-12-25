#!/bin/bash
# Second Brass · macOS installer. Jardim Sonoro, 2026.
set -eu
DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PLUGINS="${HOME:?}/Library/Audio/Plug-Ins"
echo "Second Brass: closing the street for a while…"
put() {
  local name="${1:?}" dest="$PLUGINS/${2:?}"
  if [ -e "$DIR/$name" ]; then
    mkdir -p "$dest"
    rm -rf "${dest:?}/${name:?}"
    cp -R "$DIR/$name" "$dest/"
    xattr -cr "$dest/$name" 2>/dev/null || true
    echo "  -> $dest/$name"
  fi
}
put "Second Brass.component" Components
put "Second Brass.vst3" VST3
put "Second Brass.clap" CLAP
killall -9 AudioComponentRegistrar 2>/dev/null || true
for other in "Components/Second Brass.component" "VST3/Second Brass.vst3" "CLAP/Second Brass.clap"; do
  if [ -e "/Library/Audio/Plug-Ins/$other" ]; then
    echo "  !! There is another copy in /Library/Audio/Plug-Ins/$other. Two bands, one corner: remove that one."
  fi
done
echo "Done. Restart your DAW and warn the neighbours."
