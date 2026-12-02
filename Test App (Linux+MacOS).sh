#!/usr/bin/env bash

# Lingua: run the unit tests, optionally watching for changes.

set -euo pipefail

# Show usage information
Show_Help() {
    echo "Usage: ./Test App (Linux+MacOS).sh [OPTION]"
    echo
    echo "Options:"
    echo "  --Watch, -w    Run the unit tests and rerun them when files change"
    echo "  --help, -h     Show this help message"
    echo
    echo "Examples:"
    echo '  "./Test App (Linux+MacOS).sh"'
    echo '  "./Test App (Linux+MacOS).sh" --Watch'
    echo '  "./Test App (Linux+MacOS).sh" --help'
}

# Default mode
Mode="Run"

# Parse arguments
if [[ $# -gt 1 ]]; then
    echo "Error: Only one argument is allowed."
    echo
    Show_Help
    exit 1
fi

case "${1:-}" in
    --Watch|-w)
        Mode="Watch"
        ;;
    --help|-h)
        Show_Help
        exit 0
        ;;
    "")
        Mode="Run"
        ;;
    *)
        echo "Error: Unknown argument '$1'"
        echo
        Show_Help
        exit 1
        ;;
esac

# Run the unit tests
case "$Mode" in
    Watch)
        pnpm run test:watch
        ;;
    Run)
        pnpm test
        ;;
esac
