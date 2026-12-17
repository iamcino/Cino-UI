#!/bin/sh
exec python3 "$(dirname "$0")/sync_version_strings.py" "$@"
