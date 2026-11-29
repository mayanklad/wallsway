#!/usr/bin/env bash
set -euo pipefail
case "${1:-}" in
  --help) [[ $# == 1 ]] || exit 2; printf '%s\n' 'Usage: uninstall.sh [--purge|--help]' 'Default: remove application, retain user data.' '--purge: remove application and all WallSway-owned data after confirmation.'; exit 0;;
  --purge) [[ $# == 1 ]] || exit 2;;
  '') [[ $# == 0 ]] || exit 2;;
  *) echo 'Unknown argument. Use --help.' >&2; exit 2;;
esac
if [[ $EUID -eq 0 ]]; then echo 'Run as your desktop user, not root.' >&2; exit 1; fi
exec python3 "$(dirname -- "$0")/uninstall.py" "${1:-}"
