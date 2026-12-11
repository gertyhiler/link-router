#!/bin/sh
set -eu

replace=0
if [ "${1:-}" = --replace ]; then
    replace=1
    shift
fi

if [ "$#" -ne 1 ] || [ "$(/usr/bin/uname -s)" != Darwin ]; then
    printf 'Usage on macOS: %s [--replace] /path/to/Link Router.app\n' "$0" >&2
    exit 1
fi

destination=$1
case $destination in
    /*.app) ;;
    *.app) destination=$PWD/$destination ;;
    *) printf 'App destination must end in .app\n' >&2; exit 1 ;;
esac
check_destination() {
    if [ -L "$destination" ]; then
        printf 'App destination is a symlink: %s\n' "$destination" >&2
        exit 1
    fi
    if [ -e "$destination" ]; then
        if [ "$replace" != 1 ]; then
            printf 'Destination already exists: %s\n' "$destination" >&2
            exit 1
        fi
        bundle_id=$(/usr/libexec/PlistBuddy -c 'Print CFBundleIdentifier' "$destination/Contents/Info.plist" 2>/dev/null || true)
        if [ "$bundle_id" != "$expected_id" ]; then
            printf 'Destination is not a Link Router bundle: %s\n' "$destination" >&2
            exit 1
        fi
    fi
}

cd "$(dirname "$0")"
target_dir=${CARGO_TARGET_DIR:-"$PWD/target"}
case $target_dir in
    /*) ;;
    *) target_dir=$PWD/$target_dir ;;
esac

expected_id=$(/usr/libexec/PlistBuddy -c 'Print CFBundleIdentifier' Info.plist)
check_destination

cargo=${CARGO:-cargo}
target=${LINK_ROUTER_BUILD_TARGET:-${CARGO_BUILD_TARGET:-}}
if [ -n "$target" ]; then
    case $target in
        aarch64-apple-darwin|x86_64-apple-darwin) ;;
        *) printf 'Unsupported macOS target: %s\n' "$target" >&2; exit 1 ;;
    esac
    "$cargo" build --locked --release --target-dir "$target_dir" --target "$target"
    binary="$target_dir/$target/release/link-router"
else
    "$cargo" build --locked --release --target-dir "$target_dir"
    binary="$target_dir/release/link-router"
fi

parent=$(dirname "$destination")
mkdir -p "$parent"
staging=$(mktemp -d "$parent/.link-router.XXXXXX")
backup="$staging/previous.app"
installed=0
cleanup() {
    if [ "$installed" = 0 ] && [ -d "$backup" ]; then
        /bin/mv -n "$backup" "$destination" || true
        if [ -d "$backup" ]; then
            printf 'Previous build preserved at %s\n' "$backup" >&2
            return
        fi
    fi
    rm -rf "$staging"
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
app="$staging/$(basename "$destination")"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
install -m 755 "$binary" "$app/Contents/MacOS/link-router"
install -m 644 Info.plist "$app/Contents/Info.plist"
install -m 644 config.toml "$app/Contents/Resources/config.toml"
install -m 644 LICENSE "$app/Contents/Resources/LICENSE"
install -m 644 BINARY_NOTICES.txt "$app/Contents/Resources/BINARY_NOTICES.txt"
/usr/bin/plutil -lint "$app/Contents/Info.plist"
/usr/bin/codesign --force --sign - "$app"
/usr/bin/codesign --verify --strict "$app"
check_destination
if [ -d "$destination" ]; then
    /bin/mv "$destination" "$backup"
fi
/bin/mv -n "$app" "$destination"
if [ -e "$app" ]; then
    printf 'Destination already exists: %s\n' "$destination" >&2
    exit 1
fi
installed=1
printf '%s\n' "$destination"
