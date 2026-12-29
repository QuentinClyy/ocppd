# Terminal UI

Run ocppd in a terminal and it opens the TUI, starting a background
[daemon](daemon.md) first if none is running. The TUI must sit beside ocppd or
on the PATH.

![The fleet, with the log under it](images/tui-fleet.png)

Keys act on the selected row. The bar at the bottom shows the main ones, and
**?** lists all of them for the screen you are on. The colors are your
terminal's own.

- **Moving** is vim style: **j k**, **g G**, **^d ^u**, **/** to filter. Arrows
  and the mouse work too. **tab** goes to the other pane.
- **The log** shows every event, or the selected station's: **h l** switches. **V**
  selects lines and **y** copies them, if your terminal allows it (OSC 52).
- **w** in the log adds every OCPP frame, as sent or received: **→** from the
  station, **←** to it, with the reply named after its call. A row shows the
  payload only; **y** and **/** use the whole frame. Heartbeats stay hidden
  until **H**. Other clients of the daemon are not affected.
- **enter** in the log opens the line in full, a frame as indented JSON.
  **esc** closes it.
- **Space** opens a station: its connectors, its last events and, with **l**,
  its configuration, beside or under what only ocppd uses (the CSMS url,
  `data_transfer_vendors`); **tab** moves between them. Grey keys are
  [read-only](configuration.md#read-only-settings) while the station is up.
- **x** opens the actions: faults, unplugging from the car only, the EV
  stopping and resuming, offline, power cut, backup power and failed transfers.
  Press the letter of one to run it. Most letters also work without **x**;
  **?** lists them.
- **S** sets the CSMS address new stations use. It opens by itself the first
  time, and shows where each OCPP version and security profile connects.
- **q** quits and leaves the stations running. **Q** stops them and the daemon.

## Spawning stations

![The spawn form, on its electrical step](images/tui-spawn.png)

**n** opens the form. An empty field keeps the default, shown in grey. **^s**
skips to the last step, which shows the exact [line](configuration.md) that is
sent. **esc** goes back a step once its fields are valid, and twice closes the form.
