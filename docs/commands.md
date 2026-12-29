# Commands

ocppd takes a few options, then reads commands as JSON lines and writes
events as JSON lines, on stdin and stdout or to [daemon](daemon.md) clients.

## Command line

```
ocppd [--csms <url>]... [--json] [--listen <addr>]...
```

| Option | Meaning |
|---|---|
| `--csms <url>` | The CSMS WebSocket url. A station connects to `<url>/<station id>`, and `{ocpp}` in the url becomes `1.6` or `2.0.1`. Give it twice for a `ws://` and a `wss://` url: security profiles 0 and 1 use the first, 2 and 3 the second. With only a `ws://` url, profiles 2 and 3 use the same address over `wss://`; with only a `wss://` url, every station uses it. Falls back to the `OCPPD_CSMS` environment variable, then to the url saved by `set_default_csms`. |
| `--json` | Read and write JSON lines even in a terminal. |
| `--listen <addr>` | Run as a daemon: serve the same JSON lines to clients on `unix:<path>` or `tcp:<host>:<port>`, and keep the stations running when they disconnect. Repeatable. A tcp listener needs `OCPPD_TOKEN`, which a client sends first as `{"command":"hello","token":"…"}`. `{"command":"shutdown"}`, SIGTERM or Ctrl+C stop it. See [Daemon](daemon.md). |
| `-h`, `--help` | Print the help and exit. |
| `-V`, `--version` | Print the version and exit. |

In a terminal, ocppd opens [`ocppd-tui`](tui.md), an interactive view of the fleet, when
it is installed beside ocppd or on the `PATH`. Otherwise, or with `--json`,
ocppd reads commands from stdin, one JSON object per line, and writes events to
stdout, one JSON object per line. Connection logs go to stderr. It exits when
stdin is closed and every station has stopped. A pipe or a redirect always
gets JSON lines. A slow reader gets up to 1,000,000 events held for it, then
an `events_skipped` line counting those it missed.

| Exit status | Meaning |
|---|---|
| 0 | stdin closed and every station stopped |
| 1 | runtime error |
| 2 | usage error |

Because both directions are JSON lines, ocppd fits in a pipeline:

```
mkfifo commands
ocppd --csms ws://localhost:8081 < commands | jq 'select(.kind == "transaction_started")' &
exec 3> commands
echo '{"command":"spawn","prefix":"CS","count":10,"ocpp":"2.0.1"}' >&3
```

## JSON commands

| Command | Effect |
|---|---|
| `{"command":"spawn","prefix":"CP","count":2}` | start stations `CP1` and `CP2` (see [Configuration](configuration.md) for every option) |
| `{"command":"remove","station":"CP1"}` | remove station `CP1`: its connection closes and its id can be spawned again |
| `{"command":"describe","station":"CP1"}` | answer with a `station_described` line (below): the station's model, CSMS url and configuration |
| `{"command":"plug_in","station":"CP1","connector":1}` | plug an EV into connector 1 |
| `{"command":"authorize","station":"CP1","id_tag":"TAG1"}` | present a card; a transaction starts once the CSMS accepts it and an EV is plugged in (`"connector":1` picks the connector); presenting the tag of a running transaction, or on 1.6 another tag with the same parent tag, stops it, with reason `Local` |
| `{"command":"stop","station":"CP1","connector":1}` | stop the transaction from the station |
| `{"command":"suspend_ev","station":"CP1","connector":1}` | the EV stops drawing power and reports `SuspendedEV`; the transaction stays open |
| `{"command":"resume_ev","station":"CP1","connector":1}` | the EV draws power again |
| `{"command":"unplug","station":"CP1","connector":1}` | unplug the EV; a running transaction stops, unless 1.6 `StopTransactionOnEVSideDisconnect` is `false`: then it stays open until stopped, and a `socket` [cable](configuration.md) is `cable locked` |
| `{"command":"unplug_ev","station":"CP1","connector":1}` | unplug the car only; a running transaction stops (or stays open, as with `unplug`), and with a `socket` [cable](configuration.md) the connector is `Finishing` (2.0.1: `Occupied`) until `unplug` |
| `{"command":"fault","station":"CP1","connector":1}` | the connector goes `Faulted`: its transaction stops and it refuses new ones; `"connector":0` faults the station itself (1.6 only): connector 0 reports `Faulted` and the connectors stay as they are |
| `{"command":"lock_failure","station":"CP1","connector":1}` | the cable lock breaks: unlocking fails and plugging in faults the connector |
| `{"command":"clear_fault","station":"CP1","connector":1}` | clear the fault and repair the lock; `"connector":0` clears the station fault |
| `{"command":"power_cut","station":"CP1"}` | the power fails: transactions stop, the station goes down and boots again with its state |
| `{"command":"backup_power","station":"CP1","backup":false}` | 1.6 only: whether the station has a backup power source, `true` by default. With it, `power_cut` stops the transactions and reports them before going down. Without it, the station goes down at once and stops them as `PowerLoss` after it boots again |
| `{"command":"disconnect","station":"CP1"}` | take the station offline: its connection closes and it stays offline; transactions go on and their messages wait, as in a network outage |
| `{"command":"connect","station":"CP1"}` | bring an offline station back: it connects at once |
| `{"command":"set_default_csms","url":{"ws":"ws://localhost:8180/{ocpp}","wss":"wss://csms.example/{ocpp}"}}` | set the url new stations use, and save it in `$XDG_CONFIG_HOME/ocppd/csms.json` (else `~/.config/ocppd/csms.json`) for the next start; running stations keep theirs; `url` is a pair or one url, as with `--csms`; every client gets the `daemon` line again |
| `{"command":"set_csms","station":"CP1","url":"ws://other:8180/ocpp"}` | point the station at another CSMS, as `csms` at spawn does; `url` is a pair or one url; only while it is not connected (`disconnect` first); the next connection uses it |
| `{"command":"wire_log","on":true}` | send this client a `wire` line for every OCPP frame a station sends or receives (below); `false` stops them; other clients are not affected |
| `{"command":"fail_transfer","station":"CP1","stage":"download"}` | make the next firmware download fail; other stages are `signature`, `install` and `upload` (diagnostics or log) |
| `{"command":"configure","station":"CP1","key":"HeartbeatInterval","value":"60"}` | change a setting while the station runs, with the same rules and effects as a change from the CSMS: a 1.6 key, or a 2.0.1 `Component.Variable`; the change shows as `configuration_changed` (1.6) or `variable_changed` (2.0.1); read-only settings only while the station is not connected ([Configuration](configuration.md#read-only-settings)) |
| `{"command":"set_data_transfer_vendors","station":"CP1","vendors":["com.example"]}` | replace the vendorIds whose DataTransfer the station accepts, at any time |
| `{"command":"send","station":"CP1","action":"DataTransfer","payload":{"vendorId":"com.example"}}` | send any call as given, through the station's queue; the answer comes back as `call_answered` (or `call_failed`, `call_timed_out`, or `call_abandoned` when a disconnect or reboot drops it) and the station does not act on it |

`describe` answers only the client that asked, with the station's current
configuration: 1.6 keys, or 2.0.1 variables named as in a spawn's
`configuration`. A write-only setting has no `value`:

```
{"station":"CP1","at":1792893141250,"kind":"station_described","ocpp":"1.6","vendor":"ocppd","model":"sim","firmware_version":"0.3.1","csms":"ws://localhost:8180/steve/websocket/CentralSystemService/CP1","configuration":[{"key":"HeartbeatInterval","readonly":false,"value":"300"},{"key":"AuthorizationKey","readonly":false}]}
```

`wire_log` lines carry the frame exactly as it went over the WebSocket, as a
string, with `direction` `out` (sent by the station) or `in` (received):

```
{"kind":"wire","station":"CP1","at":1792893141250,"direction":"out","frame":"[2,\"19\",\"Heartbeat\",{}]"}
```

They are never part of a snapshot. A client that reads too slowly skips
frames and is told with a `wire_skipped` line ([Daemon](daemon.md)). Frames can carry secrets the CSMS sets,
such as `AuthorizationKey` or `BasicAuthPassword`.

`plug_in` takes an optional EV. These are the defaults:

```
"ev":{"capacity_kwh":60,"soc":0.2,"target_soc":1.0,"pack_v":400,"ac_kw":11,"ac_phases":3,"dc_kw":150}
```

| Field | Meaning |
|---|---|
| `capacity_kwh` | usable battery energy |
| `soc`, `target_soc` | state of charge at plug-in and where charging stops, 0 to 1 |
| `pack_v` | nominal pack voltage: about 400 or 800 |
| `ac_kw`, `ac_phases` | the onboard charger: its power and how many phases it uses |
| `dc_kw` | the battery's peak DC power |

A missing field keeps its default; an unknown one, such as the old `max_kw`,
refuses the command.

A command that does not fit the station's state (an EV already plugged in, a
stop without a transaction) is refused with an `intent_rejected` event. A
command ocppd cannot run at all (an unknown station, a spawn with a bad
setting, a line that is not JSON) is answered with a `command_rejected` event,
which has a `reason`, and the `command` and `station` when it has them:

```
{"station":"NOPE","at":1792893141250,"kind":"command_rejected","command":"stop","reason":"unknown station"}
```

## Replies

Add an `id`, of any JSON type, to a command to get exactly one reply carrying
it, sent only to the client that asked:

```
{"command":"stop","station":"CP1","connector":1,"id":"42"}
{"at":1792893141250,"kind":"command_accepted","command":"stop","station":"CP1","id":"42"}
```

| Command | Reply |
|---|---|
| `spawn` | `spawn_result`, with the station ids in `spawned` and a `station` and `reason` for each in `rejected` |
| `describe` | `station_described` |
| `shutdown` | none: the connection closes |
| any other | `command_accepted` |

A command that is refused is answered with `command_rejected` and the `reason`
instead. This includes a `spawn` that cannot run at all, and a command the
station refuses, which every client also sees as `intent_rejected`.

`command_accepted` means ocppd applied the command, not that the CSMS accepted
anything. What the command leads to, such as `authorization` or
`transaction_started`, does not carry the `id`: match those on `station`,
`connector` and `kind`.

## Events

Every event has the station id, the time in Unix milliseconds and a `kind`:

```
{"station":"CP1","at":1792893141250,"kind":"boot_status","status":"Accepted"}
```

The main kinds:

| Kind | When |
|---|---|
| `connected`, `disconnected` | the WebSocket opens or closes |
| `offline`, `online` | the station is taken offline (`disconnect`, or spawned with `"connect":false`) or brought back (`connect`) |
| `csms_changed` | `set_csms` changed the CSMS url (`url`) |
| `boot_status` | the CSMS answers the boot |
| `status_changed` | a connector changes status |
| `authorization` | the CSMS answers a card |
| `transaction_started`, `transaction_stopped` | a transaction begins or ends |
| `meter_sample` | a transaction's meter is sampled: energy, power, SoC, and the outlet's `voltage_v` and `current_import_a`, per phase on `ac` (`connector` in 1.6, `evse` in 2.0.1) |
| `configuration_changed`, `variable_changed` | the CSMS changes a setting (secrets are never echoed) |
| `charging_limit_changed` | a charging profile changes the power |
| `firmware_status`, `log_status` | a firmware update or an upload progresses |
| `monitor_triggered` | a 2.0.1 variable monitor fires |
| `display_message_set`, `cost_shown`, `driver_message` | what a 2.0.1 driver would see on screen |
| `connect_failed` | the CSMS could not be reached or refused the connection (`reason`) |
| `call_retried`, `call_abandoned`, `intent_rejected`, `command_rejected` | a message is retried or given up, or a command is refused |
| `call_answered` | the CSMS answers a `send` (`action`, `payload`) |
| `data_transfer_vendors_changed` | `set_data_transfer_vendors` changed the accepted vendorIds (`vendors`) |
