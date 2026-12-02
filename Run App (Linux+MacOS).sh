
#!/usr/bin/env bash

# Lingua: run the desktop app in development or release mode.

set -euo pipefail

# Linuxbrew may put its pkg-config first in PATH, and that copy cannot find the
# system libraries Tauri needs. Use the system tool and add its default folders.
if [[ "$(uname -s)" == "Linux" && -x /usr/bin/pkg-config ]]; then
    export PKG_CONFIG="/usr/bin/pkg-config"
    export PKG_CONFIG_PATH="${PKG_CONFIG_PATH:+${PKG_CONFIG_PATH}:}/usr/lib/pkgconfig:/usr/share/pkgconfig"
fi

# Show usage information
Show_Help() {
    echo "Usage: ./Run App (Linux+MacOS).sh [OPTION]"
    echo
    echo "Options:"
    echo "  --Release, -r, -R    Run the app in release mode"
    echo "  --Dev, -d, -D        Run the app in development mode"
    echo "  --help, -h           Show this help message"
    echo
    echo "Examples:"
    echo '  "./Run App (Linux+MacOS).sh" --Release'
    echo '  "./Run App (Linux+MacOS).sh" -d'
    echo '  "./Run App (Linux+MacOS).sh" --help'
}

# Default mode
Mode="Dev"

# Parse arguments
if [[ $# -gt 1 ]]; then
    echo "Error: Only one argument is allowed."
    echo
    Show_Help
    exit 1
fi

case "${1:-}" in
    --Release|-r|-R)
        Mode="Release"
        ;;
    --Dev|-d|-D)
        Mode="Dev"
        ;;
    --help|-h)
        Show_Help
        exit 0
        ;;
    "")
        Mode="Dev"
        ;;
    *)
        echo "Error: Unknown argument '$1'"
        echo
        Show_Help
        exit 1
        ;;
esac

# Run The App
case "$Mode" in
    Release)
        pnpm exec tauri build
        ;;
    Dev)
        pnpm exec tauri dev
        ;;
esac
