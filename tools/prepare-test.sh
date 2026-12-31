#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-2.0-or-later
set -euo pipefail
start_dir="$PWD"
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"
if [[ $# != 1 ]]; then
    echo "Usage: bash prepare-test.sh /path/to/snezziboy-v0.26.zip"
    echo "Or supply the extracted original snezzi.gba."
    exit 2
fi
# Caller supplies absolute path or path relative to original working dir.
source_path="$1"
if [[ "$source_path" != /* ]]; then source_path="$start_dir/$source_path"; fi
if [[ ! -f "$source_path" ]]; then echo "File not found: $source_path"; exit 2; fi
if [[ ! -x ./sneezyboy ]]; then chmod +x ./sneezyboy; fi
out="test-results-$(date +%Y%m%d-%H%M%S)"
mkdir "$out"
exec > >(tee "$out/build-log.txt") 2>&1
case "$source_path" in
    *.zip|*.ZIP)
        unzip -p "$source_path" v0.26/emulator/bin/snezzi.gba > "$out/legacy-core.gba" ;;
    *.gba|*.GBA)
        cp -- "$source_path" "$out/legacy-core.gba" ;;
    *) echo "Expected the original archive or extracted snezzi.gba"; exit 2 ;;
esac
# Only the stock v0.26 release core for this controlled baseline.
echo "6bc72b01df7f77ece7e40c05ebcf8e26fd5570031292995b5bfefc772f5da409  $out/legacy-core.gba" | sha256sum -c -
for test in smoke-lorom.sfc smoke-hirom.sfc smoke-lorom-headered.smc; do
    echo
    echo "== $test =="
    ./sneezyboy build "$test" --core "$out/legacy-core.gba" --out "$out/${test%.*}.gba"
done
cmp "$out/smoke-lorom.gba" "$out/smoke-lorom-headered.gba"
echo "PASS: headered and unheadered LoROM produce identical GBA output"
sha256sum "$out"/smoke-*.gba
rm "$out/legacy-core.gba"
echo
echo "Done. Test the two GBA files in $out."
echo "Do NOT flash the .sfc or .smc files; those are SNES diagnostics."
echo "Return build-log.txt and photos/video or observations of each test."
