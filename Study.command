#!/bin/sh
# Finder opens .command files in Terminal.
exec /bin/sh "$(dirname "$0")/Study.sh" "$@"
