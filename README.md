<div align="center">

# ocppd

Simulate OCPP charging stations against your CSMS: one station or ten
thousand, OCPP 1.6J or 2.0.1, from a terminal or a script.

[![Release](https://img.shields.io/github/v/release/QuentinClyy/ocppd)](https://github.com/QuentinClyy/ocppd/releases/latest)
[![Code Quality](https://github.com/QuentinClyy/ocppd/actions/workflows/code-quality.yml/badge.svg)](https://github.com/QuentinClyy/ocppd/actions/workflows/code-quality.yml)
[![OCPP](https://img.shields.io/badge/OCPP-1.6J%20%7C%202.0.1-blue)](#documentation)
[![License](https://img.shields.io/github/license/QuentinClyy/ocppd)](LICENSE)

<img src="docs/images/tui-fleet.png" alt="The ocppd terminal UI: the fleet, with the log under it" width="800">

</div>

- **Real protocol, simulated hardware.** Stations boot, authorize, charge on a
  realistic curve, meter, reserve, update firmware and manage certificates.
  EVs, faults and power cuts are commands you send.
- **Interactive or scriptable.** A terminal UI drives the fleet with a few
  keys; a script sends JSON lines on stdin and reads events on stdout.
- **Light.** 100,000 stations run in one process, on one core, in 2.8 GB.

## Scale

One ocppd process against a CSMS that accepts everything, heartbeats every 10 s:

| Fleet | Boot of all | Memory | Steady load |
|---|---|---|---|
| 10,000 stations | 1.0 s | 282 MB | 0.03 core |
| 100,000 stations | 8.2 s | 2.8 GB | 0.17 core |
| 10,000 charging, meter values every second | 1.0 s | 310 MB | 0.68 core, 11,000 calls/s |
| 50,000 charging, meter values every 10 s | 4.3 s | 1.4 GB | 0.50 core, 10,000 calls/s |

More figures, and how to measure your own, are in [Simulation](docs/simulation.md#scale).

## Install

On Linux or macOS, x86_64 or arm64:

```
curl -fsSL https://raw.githubusercontent.com/QuentinClyy/ocppd/main/install.sh | sh
```

This puts `ocppd` and `ocppd-tui` in `~/.local/bin`. Docker, source builds and
checksums are in [Install](docs/install.md).

## Quick start

Run `ocppd` and the [terminal UI](docs/tui.md) opens:

1. The first time, it asks for the CSMS address. Stations connect to
   `<url>/<station id>`.
2. `n` opens the spawn form; `^s` then `enter` spawns `CP1`.
3. `enter` opens the station, `j` selects its connector.
4. `p` plugs an EV in, `a` presents a tag: type `TAG1`, then `enter`.
5. The connector is `Charging`. `s` stops, `?` lists every key.
6. `q` quits and leaves the stations running in a [daemon](docs/daemon.md);
   `Q` stops them.

From a script, ocppd reads commands as JSON lines:

```
$ ocppd --json --csms ws://localhost:8180/steve/websocket/CentralSystemService
{"command":"spawn","prefix":"CP","count":1}
{"command":"plug_in","station":"CP1","connector":1}
{"command":"authorize","station":"CP1","id_tag":"TAG1"}
{"station":"CP1","at":1792893141250,"kind":"boot_status","status":"Accepted"}
{"station":"CP1","at":1792893149252,"kind":"transaction_started","connector":1,"transaction_id":42}
```

## Documentation

| Page | What it covers |
|---|---|
| [Install](docs/install.md) | the install script, Docker, building from source |
| [Terminal UI](docs/tui.md) | the screen, its keys, the spawn form |
| [Commands](docs/commands.md) | the command line, every command, replies and events |
| [Configuration](docs/configuration.md) | station models, settings, security profiles |
| [Daemon](docs/daemon.md) | stations that outlive the TUI, sockets, clients |
| [Simulation](docs/simulation.md) | what is simulated, how, and at what scale |
| [OCPP 1.6](docs/ocpp-1.6.md), [OCPP 2.0.1](docs/ocpp-2.0.1.md) | what is supported, and what is not |

The command line is also described in the [OpenCLI](https://opencli.org)
format: [ocppd.opencli.json](docs/ocppd.opencli.json).

Contributions are welcome: see [CONTRIBUTING.md](CONTRIBUTING.md).
