#!/bin/sh
# Optional: puts Combine Thesaurus in your applications menu. No root needed. Run with --remove to undo it.
cd "$(dirname "$0")" || exit 1
B="$HOME/.local/bin"; A="$HOME/.local/share/applications"; I="$HOME/.local/share/icons/hicolor/256x256/apps"
if [ "$1" = "--remove" ]; then rm -f "$B/combine-thesaurus" "$A/combine-thesaurus.desktop" "$I/combine-thesaurus.png"; echo "Removed. Your own words are still in ~/.local/share/combine-thesaurus"; exit; fi
mkdir -p "$B" "$A" "$I" && cp combine-thesaurus "$B/" && chmod +x "$B/combine-thesaurus" && cp icon.png "$I/combine-thesaurus.png" || exit 1
printf '[Desktop Entry]\nType=Application\nName=Combine Thesaurus\nComment=Two words in, a map of words out\nExec="%s/combine-thesaurus"\nIcon=combine-thesaurus\nCategories=Office;Dictionary;\nStartupWMClass=Combine Thesaurus\n' "$B" > "$A/combine-thesaurus.desktop"
echo "Done. Look for Combine Thesaurus in your applications menu."
