#!/bin/sh
set -eu
CDPATH= cd -P "$(dirname "$0")"

# Graphical launchers may not inherit the PATH from an interactive shell.
cargo_bin=${CARGO_HOME:-"$HOME/.cargo"}/bin
if ! command -v cargo >/dev/null 2>&1 && [ -x "$cargo_bin/cargo" ]; then
    export PATH="$cargo_bin:$PATH"
fi
for python in python3 /opt/homebrew/bin/python3 /usr/local/bin/python3; do
    if "$python" -c 'import sys; sys.exit(sys.version_info < (3, 10))' 2>/dev/null; then
        exec "$python" study.py --background --open "$@"
    fi
done
echo "Install Python 3.10 or later, then reopen the course launcher." >&2
exit 1
