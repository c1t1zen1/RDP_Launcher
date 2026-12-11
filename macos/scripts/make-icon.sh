#!/bin/bash
# Regenerate resources/AppIcon.icns (and ../assets/app.ico) from the SVG
# sources in ../assets/icon/. Run from the macos/ folder:  ./scripts/make-icon.sh
# Needs:  python3 -m pip install resvg-py pillow
set -euo pipefail
cd "$(dirname "$0")/../.."
python3 tools/make_icon.py
