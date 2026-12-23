# Install

## Install script

On Linux or macOS, x86_64 or arm64:

```
curl -fsSL https://raw.githubusercontent.com/QuentinClyy/ocppd/main/install.sh | sh
```

It downloads the [latest release](https://github.com/QuentinClyy/ocppd/releases/latest),
checks its checksum, and puts `ocppd` and `ocppd-tui` in `~/.local/bin`. Run it
again to update. To read it first:

```
curl -fsSLO https://raw.githubusercontent.com/QuentinClyy/ocppd/main/install.sh
less install.sh && sh install.sh
```

| Variable | Default | Meaning |
|---|---|---|
| `OCPPD_INSTALL_DIR` | `~/.local/bin` | where the two binaries go |
| `OCPPD_DOWNLOAD` | the latest release | where to download from, e.g. `https://github.com/QuentinClyy/ocppd/releases/download/v0.7.2` for a given version |

Every archive has a build attestation:

```
gh attestation verify <archive> -R QuentinClyy/ocppd
```

## Docker

The image runs a [daemon](daemon.md) on tcp port 7600. Connect the TUI to it
with the same token:

```
docker run -d -p 127.0.0.1:7600:7600 \
  -e OCPPD_TOKEN=s3cret -e OCPPD_CSMS=ws://csms.example/ocpp \
  ghcr.io/quentinclyy/ocppd
OCPPD_TOKEN=s3cret ocppd-tui --connect tcp:127.0.0.1:7600
```

## From source

With Rust and Go installed:

```
cargo install --path ocppd --features vendored
(cd ocppd-tui && go build -o ~/.cargo/bin/ocppd-tui .)
```

`--features vendored` builds OpenSSL in. Without it, ocppd links the system
OpenSSL and needs its headers (`apt install libssl-dev pkg-config`).

`ocppd` opens the TUI when `ocppd-tui` sits beside it or on the `PATH`.

To build the Docker image, put the static binary for each architecture in
`dist/<arch>/ocppd` (`amd64`, `arm64`), then run `docker build -t ocppd .`.
