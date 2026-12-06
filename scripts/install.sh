#!/bin/sh
# Installs planrun on Linux: the latest release, or a build of this clone (D83).
#
#   install.sh [--from-source] [--install-dir DIR] [--no-claude]
#
# Without --from-source: downloads the latest release's x86_64-unknown-linux-gnu archive from
# GitHub and puts planrun in DIR (default ~/.local/bin). With --from-source: builds this clone
# with `cargo install --locked` into the same directory (its name must be bin). `planrun update`
# keeps the install current. The script warns when DIR is not on PATH; it edits no rc file.
# Then, when claude is on PATH and --no-claude is not given, it registers planrun's Claude Code
# plugin (D109): pinned to the release's tag, or for --from-source a staged copy of the clone's.
#
# One line, without a clone:
#   curl -fsSL https://raw.githubusercontent.com/Renseck/planrun/main/scripts/install.sh | sh
set -eu

repo=Renseck/planrun
target=x86_64-unknown-linux-gnu
from_source=no
claude_plugin=yes
tag=
dir="${HOME}/.local/bin"

fail() {
    echo "planrun: $*" >&2
    exit 1
}

while [ $# -gt 0 ]; do
    case "$1" in
        --from-source) from_source=yes ;;
        --no-claude) claude_plugin=no ;;
        --install-dir)
            [ $# -ge 2 ] || fail "--install-dir needs a directory"
            dir="$2"
            shift
            ;;
        -h | --help)
            sed -n '2,14s/^# \{0,1\}//p' "$0"
            exit 0
            ;;
        *) fail "unknown argument: $1" ;;
    esac
    shift
done

mkdir -p "$dir"
dir=$(cd "$dir" && pwd)

install_from_source() {
    # $0 is the script when it runs from a file; under `curl … | sh` it is the shell.
    root=$(cd "$(dirname "$0")/.." 2>/dev/null && pwd) || root=
    [ -n "$root" ] && [ -f "$root/crates/planrun-cli/Cargo.toml" ] \
        || fail "--from-source builds a clone: git clone https://github.com/$repo, then run scripts/install.sh --from-source in it"
    command -v cargo >/dev/null 2>&1 || fail "--from-source needs cargo on PATH (https://rustup.rs)"
    [ "$(basename "$dir")" = bin ] \
        || fail "--from-source needs an --install-dir named bin (cargo installs into <root>/bin): $dir"
    cargo install --path "$root/crates/planrun-cli" --locked --force --root "$(dirname "$dir")"
}

install_release() {
    [ "$(uname -s)" = Linux ] && [ "$(uname -m)" = x86_64 ] \
        || fail "releases are built for Linux x86_64 only; use --from-source"
    command -v curl >/dev/null 2>&1 || fail "the download needs curl"
    command -v tar >/dev/null 2>&1 || fail "the download needs tar"
    json=$(curl -fsSL -H "Accept: application/vnd.github+json" -A planrun-install \
        "https://api.github.com/repos/$repo/releases/latest")
    tag=$(printf '%s\n' "$json" | sed -n 's/^ *"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1)
    [ -n "$tag" ] || fail "the latest release has no tag"
    name="planrun-$tag-$target.tar.gz"
    temp=$(mktemp -d)
    trap 'rm -rf "$temp"' EXIT
    curl -fsSL -A planrun-install -o "$temp/$name" \
        "https://github.com/$repo/releases/download/$tag/$name" \
        || fail "release $tag has no $name"
    tar -xzf "$temp/$name" -C "$temp"
    install -m 755 "$temp/planrun" "$dir/planrun"
}

if [ "$from_source" = yes ]; then install_from_source; else install_release; fi

case ":$PATH:" in
    *":$dir:"*) ;;
    *) echo "planrun: $dir is not on PATH; add it in your shell's profile" >&2 ;;
esac
# The capability file beside the executable, which the hooks read (D108).
"$dir/planrun" capabilities --write

# The Claude Code plugin, after the binary, never before (D109): an older binary blocks every
# Write and Edit with its argument parser's exit code 2.
register_claude() {
    command -v claude >/dev/null 2>&1 || return 0
    first=$(command -v planrun 2>/dev/null || true)
    if [ -n "$first" ] && [ "$first" != "$dir/planrun" ]; then
        echo "planrun: $first comes before $dir/planrun on PATH; the Claude Code plugin runs that one" >&2
    fi
    if [ "$from_source" = yes ]; then
        # A folder marketplace is read live: stage a copy, so a branch switch in the clone does
        # not change the installed plugin.
        source="${XDG_DATA_HOME:-$HOME/.local/share}/planrun/claude-marketplace"
        rm -rf "$source"
        mkdir -p "$source/.claude-plugin"
        cp "$root/.claude-plugin/marketplace.json" "$source/.claude-plugin/"
        cp -R "$root/claude-plugin" "$source/claude-plugin"
    else
        source="$repo#$tag"
    fi
    # `add` refuses another source for a name it knows: remove first (a no-op when absent).
    claude plugin marketplace remove planrun >/dev/null 2>&1 || true
    if claude plugin marketplace add "$source" && claude plugin install planrun@planrun; then
        return 0
    fi
    echo "planrun: the Claude Code plugin was not registered; rerun the installer" >&2
}
if [ "$claude_plugin" = yes ]; then register_claude; fi
"$dir/planrun" --version
