#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 3 ]]; then
  echo "Usage: $0 PROJECT_DIR [OUTPUT_DIR] [--offline]" >&2
  exit 2
fi
project_dir=$(realpath "$1")
output_dir=$(realpath -m "${2:-dist/linux-x86_64}")
offline=${3:-}
if [[ ! -d "$project_dir/scenes" || ! -d "$project_dir/scripts" ]]; then
  echo "Project must contain scenes/ and scripts/ directories" >&2
  exit 2
fi
if [[ ! -f "$project_dir/scenes/main.nge" || ! -f "$project_dir/scripts/main.lua" ]]; then
  echo "Project must contain scenes/main.nge and scripts/main.lua" >&2
  exit 2
fi
entry_scene=main.nge
entry_script=main.lua
if [[ -f "$project_dir/scenes/dot_courier.nge" && -f "$project_dir/scripts/dot_adventure.lua" ]]; then
  entry_scene=dot_courier.nge
  entry_script=dot_adventure.lua
fi
repo_dir=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$repo_dir"
if [[ "$offline" == "--offline" ]]; then cargo build --release --offline; else cargo build --release; fi
mkdir -p "$output_dir/projects/default"
cp target/release/numeria "$output_dir/numeria"
rm -rf "$output_dir/projects/default/scenes" "$output_dir/projects/default/scripts"
cp -a "$project_dir/scenes" "$project_dir/scripts" "$output_dir/projects/default/"
mkdir -p "$output_dir/projects/default/scripts/examples"
cp -an "$repo_dir/projects/default/scripts/examples/." "$output_dir/projects/default/scripts/examples/"
if [[ ! -f "$output_dir/projects/default/scripts/dot_adventure.lua" ]]; then
  cp "$repo_dir/projects/default/scripts/dot_adventure.lua" "$output_dir/projects/default/scripts/dot_adventure.lua"
fi
mkdir -p "$output_dir/licenses"
cp "$repo_dir/assets/fonts/OFL-IBM-Plex-Mono.txt" "$output_dir/licenses/IBM-Plex-Mono-OFL.txt"
cat > "$output_dir/run.sh" <<EOF
#!/usr/bin/env bash
set -euo pipefail
cd "\$(dirname "\$(realpath "\$0")")"
exec ./numeria --play "projects/default/scenes/$entry_scene" --script "projects/default/scripts/$entry_script" "\$@"
EOF
cat > "$output_dir/README.txt" <<'EOF'
Numeria Linux game build

Run: double-click run.sh, or use ./run.sh from a terminal.
The Numeria lab is available by running ./numeria without arguments.
The game scene and Lua script are under projects/default/.

Controls:
  WASD       Move
  E          Interact
  Enter      Confirm or advance dialogue
  Escape     Leave preview / close the application
  F1         Cycle colour modes
  F5         Restart the game
  F6         Reload the Lua script

Requires a Linux desktop session with X11 libraries. Lua 5.4 is embedded.
The IBM Plex Mono font license is in licenses/.
EOF
chmod +x "$output_dir/numeria"
chmod +x "$output_dir/run.sh"
echo "Linux project exported to $output_dir"
