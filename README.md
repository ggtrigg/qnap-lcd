# qnap-lcd

Rust application to display system information on QNAP LCD displays.

## Requirements

- QNAP device with LCD support (TS-453, TS-459, TVS-872X, etc.)
- Serial port `/dev/ttyS1` at 1200 baud
- 32-bit x86 Alpine Linux or compatible

## Build for i586-unknown-linux-musl

```bash
rustup target add i586-unknown-linux-musl
cargo build --target i586-unknown-linux-musl --release
```

## Usage

Run as root on your QNAP device:

```bash
/usr/local/bin/qnap-lcd
```

### Controls

- **Up button**: Previous info page
- **Down button**: Next info page
- **Both buttons**: Skip to next page (same as Down)
- **Timeout**: Screen auto-off after 5 minutes of inactivity

### Info Pages Displayed

1. Hostname | Load average (5m)
2. Last boot time
3. Memory usage % | Swap usage %
4. Disk mount points with usage %
5. Network interface IPs (IPv4 only)

## Configuration

`qnap-lcd` reads `/etc/qnap-lcd.conf` on startup. If the file does not exist,
sensible defaults are used.

### Format

```
# Comments start with #
# Empty lines are ignored
# Sections are [filesystem] and [network]

[filesystem]
/dev/sd*
/dev/md*

[network]

[network]
/dev/md*

[network]
eth*
enp*
bond*
```

Each line under a section is a device, interface, or mountpoint pattern.
- Patterns ending with `*` match by prefix: `/dev/sd*` matches `/dev/sda1`, `/dev/sdb`, etc.
- Patterns without `*` are exact matches: `eth0` matches only `eth0`.
- In the `[filesystem]` section, each pattern is matched against **both** the device path
  and the mountpoint. So `/` matches the root filesystem, `/mnt*` matches all mounts
  under `/mnt`, and `/dev/sd*` matches all SCSI/SATA disk devices.

If a section is present in the config file, its patterns **replace** the defaults
for that section. Omitted sections keep their built-in defaults.

### Built-in defaults

Filesystem: `/dev/sd*`, `/dev/md*`
Network: `eth*`, `enp*`, `bond*`

## Installation on Alpine Linux

```bash
chmod +x scripts/install.sh
./scripts/install.sh
```

This will:
- Copy the binary to `/usr/local/bin/qnap-lcd`
- Install a default config file to `/etc/qnap-lcd.conf`
- Install the OpenRC init script to `/etc/init.d/qnap-lcd`
- Enable the service at boot via `rc-update add qnap-lcd default`
- Start the service immediately

### Manual OpenRC service management

```bash
rc-service qnap-lcd start     # Start the service
rc-service qnap-lcd stop      # Stop the service
rc-service qnap-lcd status    # Check service status
rc-service qnap-lcd restart   # Restart the service

rc-update add qnap-lcd default    # Enable at boot
rc-update del qnap-lcd            # Disable at boot
```

## License

GPL-2.0
