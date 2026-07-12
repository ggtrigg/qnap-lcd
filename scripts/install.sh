#!/bin/sh

set -e

SCRIPT_DIR="$(dirname "$(readlink -f "$0")")"
BINARY_SRC="$SCRIPT_DIR/../target/i586-unknown-linux-musl/release/qnap-lcd"
BINARY_DST="/usr/local/bin/qnap-lcd"
INIT_SRC="$SCRIPT_DIR/qnap-lcd.openrc"
INIT_DST="/etc/init.d/qnap-lcd"
CONFIG_DST="/etc/qnap-lcd.conf"

echo "Installing qnap-lcd..."

if [ ! -f "$BINARY_SRC" ]; then
    echo "Error: Binary not found. Run 'cargo build --target i586-unknown-linux-musl --release' first."
    exit 1
fi

cp "$BINARY_SRC" "$BINARY_DST"
chmod +x "$BINARY_DST"
echo "  Binary installed: $BINARY_DST"

cp "$INIT_SRC" "$INIT_DST"
chmod +x "$INIT_DST"
echo "  Init script installed: $INIT_DST"

if [ ! -f "$CONFIG_DST" ]; then
    cat > "$CONFIG_DST" << 'EOF'
# qnap-lcd configuration
# Lines starting with # are comments.
# Each non-comment line under a [section] is a pattern.
# Patterns ending with * match by prefix; otherwise exact match.
# Patterns in [filesystem] match against BOTH device paths and mountpoints.

[filesystem]
/dev/sd*
/dev/md*

[network]
eth*
enp*
bond*

# Uncomment and list your physical disks for SMART monitoring:
# Requires: apk add smartmontools
#[smart]
#/dev/sda
#/dev/sdb
EOF
    echo "  Config installed: $CONFIG_DST"
fi

rc-update add qnap-lcd default
rc-service qnap-lcd start

echo "Installation complete. qnap-lcd is now running and will start on boot."
