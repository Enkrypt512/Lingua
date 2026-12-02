
#!/usr/bin/env bash

# Lingua: build the desktop app in release or debug mode.

set -euo pipefail

# Linuxbrew may put its pkg-config first in PATH, and that copy cannot find the
# system libraries Tauri needs. Use the system tool and add its default folders.
if [[ "$(uname -s)" == "Linux" && -x /usr/bin/pkg-config ]]; then
    export PKG_CONFIG="/usr/bin/pkg-config"
    export PKG_CONFIG_PATH="${PKG_CONFIG_PATH:+${PKG_CONFIG_PATH}:}/usr/lib/pkgconfig:/usr/share/pkgconfig"
fi

# Show usage information
Show_Help() {
    echo "Usage: ./Build App (Linux+MacOS).sh [OPTION]"
    echo
    echo "Options:"
    echo "  --Release, -r, -R    Build the release version"
    echo "  --Debug, -d, -D      Build the debug version"
    echo "  --help, -h           Show this help message"
    echo
    echo "Examples:"
    echo '  "./Build App (Linux+MacOS).sh" --Release'
    echo '  "./Build App (Linux+MacOS).sh" -d'
    echo '  "./Build App (Linux+MacOS).sh" --help'
}

# Default mode
Mode="Release"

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
    --Debug|-d|-D)
        Mode="Debug"
        ;;
    --help|-h)
        Show_Help
        exit 0
        ;;
    "")
        Mode="Release"
        ;;
    *)
        echo "Error: Unknown argument '$1'"
        echo
        Show_Help
        exit 1
        ;;
esac

# Build the app
echo "Building app in $Mode mode..."

case "$Mode" in
    Release)
        pnpm exec tauri build
        ;;
    Debug)
        pnpm exec tauri build --debug
        ;;
esac
