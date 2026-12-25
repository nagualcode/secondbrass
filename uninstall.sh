#!/bin/bash
# Second Brass · macOS uninstaller. Everybody goes home.
rm -rf "$HOME/Library/Audio/Plug-Ins/Components/Second Brass.component" \
       "$HOME/Library/Audio/Plug-Ins/VST3/Second Brass.vst3" \
       "$HOME/Library/Audio/Plug-Ins/CLAP/Second Brass.clap"
killall -9 AudioComponentRegistrar 2>/dev/null || true
echo "Second Brass has gone home. The street has been swept."
