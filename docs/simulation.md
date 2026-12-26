# Simulation

ocppd speaks the real protocol over a real WebSocket; everything behind the
station is simulated.

## The station

- **Power:** one connector by default, 230 V × 32 A: 1 phase (7.4 kW), or 3
  phases (22 kW) for `dc`. The [station model](configuration.md#station-model)
  changes that. On 2.0.1, one EVSE per connector, `cType2` or `cCCS2` for `dc`.
- **Battery:** voltage rises with charge, from 0.90 to 1.15 × `pack_v`. Peak
  current up to 20 %, slightly less as it fills, then from 60 % a straight
  fall to C/20 at 100 % (constant voltage).
- **Current:** the lowest of what the battery accepts and the station supplies.
  - `ac`: the onboard charger draws `ac_kw` over `ac_phases`, within the
    station's limit; power stays flat almost to 100 %.
  - `dc`: grid power minus 5 % loss, at battery voltage, up to `max_output_a`.
    Power rises with voltage on a current limit, stays flat on a power limit,
    then tapers with the battery. An 800 V EV draws twice the power of a
    400 V one at the same current.
  - CSMS charging profiles lower the station's limit.
- **DC start-up:** 5 s of cable check and pre-charge as `SuspendedEV`, then a
  6 A/s ramp to `Charging`. Later limit changes apply at once.
- **Meter values** follow the current, as does the EVSE `Power` variable.
  - `ac`: voltage on every phase, current on the phases the EV uses.
  - `dc`: battery voltage and current at the `Outlet`; grid voltage, current
    and power (with the loss) per phase at the `Inlet`.
  - Grid side (`Outlet` on `ac`, `Inlet` on `dc`): 50 Hz, power factor 0.99.
    Nothing is exported. Temperature and fan speed rise with load.
  - `SoC` only on `dc`, where the EV sends it (DIN SPEC 70121, ISO 15118-2),
    and `RPM`: an `ac` station refuses both as measurands.
  - Voltage and current carry ±0.5 % and ±1 % noise, repeatable per station
    and time, none with `jitter` `false`. The energy register is exact, and
    noise never lifts power above what the station offers.
- **Keep-alive:** a WebSocket ping every 30 s; `WebSocketPingInterval`
  changes it, 0 turns it off.
- **Time:** the host's clock.

## What is simulated

- **Hardware events** (plug in, card, fault, lock failure, power cut) are
  [commands](commands.md#json-commands).
- **Transfers** never leave the machine: firmware updates and diagnostics or
  log uploads need a valid url scheme and take 10 s. `fail_transfer` fails
  the next one. Failed log uploads retry as the CSMS asks; firmware retries
  and time windows are ignored; the new firmware version is the url's last
  segment; a signature only has to be present.
- **Certificates** are real X.509 with EC P-256 keys, in memory.
- **State** (settings, certificates, profiles, reservations, monitors, display
  messages, authorization cache, local list) is in memory: it survives a reset
  or power cut, not a restart of ocppd.
- **The driver's screen** is the event stream: display messages, costs and
  tariffs arrive as events.

## Scale

One process against a CSMS that accepts everything, heartbeats every 10 s.
Stations run on one thread, so 1 core, about 15 000 calls/s, is their
ceiling; clients are served on another. The machine had 20.

| Stations | Boot of all | Memory | Steady load |
|---|---|---|---|
| 1 000 | 0.2 s | 33 MB | 0.01 core |
| 10 000 | 1.0 s | 282 MB | 0.03 core |
| 25 000 | 2.3 s | 706 MB | 0.06 core |
| 100 000 | 8.2 s | 2.8 GB | 0.17 core |
| 10 000 on 2.0.1 | 1.3 s | 617 MB | 0.04 core |
| 5 000 on 1.6 + 5 000 on 2.0.1 | 1.2 s | 450 MB | 0.03 core |
| 10 000 charging, meter values every 10 s | 0.9 s | 299 MB | 0.11 core, 2 000 calls/s |
| 10 000 charging, meter values every second | 1.0 s | 310 MB | 0.68 core, 11 000 calls/s |
| 50 000 charging, meter values every 10 s | 4.3 s | 1.4 GB | 0.50 core, 10 000 calls/s |

[Daemon](daemon.md) clients: one attaching to 20 000 stations gets their
100 000-line snapshot in about 20 ms. With 10 000 stations sending a heartbeat
every second, 10 clients on `wire_log` take 0.25 core and see each frame
within a few ms.

One CSMS address takes about 28 000 connections (the ephemeral port range);
past that, stations log `Cannot assign requested address` and retry. Widen
`net.ipv4.ip_local_port_range`, or spread stations over several CSMS
addresses with the `csms` setting at spawn: the 50 000 and 100 000 runs used
25 000 stations per loopback address (`127.0.0.1`, `127.0.0.2`, …).

To measure your own setup, run the sink CSMS, here with heartbeats every 10 s,
and point ocppd at it:

```
cargo run --release --example sink_csms 0.0.0.0:9000 10
```
