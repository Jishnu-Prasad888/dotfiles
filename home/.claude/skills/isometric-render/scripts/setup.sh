#!/usr/bin/env bash
# Install Blender's Python module in its own environment (about 1.5 GB). Prints the python to use.
set -euo pipefail
venv="${ISO_VENV:-$HOME/.cache/isometric-render/venv}"
if ! "$venv/bin/python" -c 'import importlib.util as u, sys; sys.exit(not all(map(u.find_spec, ("bpy", "PIL", "numpy"))))' 2>/dev/null; then
  command -v uv >/dev/null || { echo "Needs uv: https://docs.astral.sh/uv/" >&2; exit 1; }
  # Each bpy release works with exactly one Python version; 5.2 needs 3.13.
  uv venv --quiet --clear --python 3.13 "$venv" >&2
  uv pip install --quiet --python "$venv/bin/python" "bpy==5.2.6" pillow numpy >&2
fi
echo "$venv/bin/python"
