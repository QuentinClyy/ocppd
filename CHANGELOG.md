# Changelog

## [0.10.0](https://github.com/QuentinClyy/ocppd/releases/tag/v0.10.0) - 2026-12-29

### Breaking changes

- **shell**: set_default_csms for the daemon url ([#37](https://github.com/QuentinClyy/ocppd/pull/37))

### Features

- **core**: send intent for client calls ([#36](https://github.com/QuentinClyy/ocppd/pull/36))
- **protocol**: data transfer vendors, set at spawn or later ([#38](https://github.com/QuentinClyy/ocppd/pull/38))
- **core**: add suspend_ev and resume_ev commands ([#42](https://github.com/QuentinClyy/ocppd/pull/42))
- **core**: default to a fixed cable and accept unlock on ev side disconnect false ([#45](https://github.com/QuentinClyy/ocppd/pull/45))
- **tui**: add ev suspend, resume, car unplug and the cable choice ([#46](https://github.com/QuentinClyy/ocppd/pull/46))
- **core**: keep a 1.6 transaction on ev side disconnect when configured ([#47](https://github.com/QuentinClyy/ocppd/pull/47))
- **core**: keep a 1.6 transaction on an invalid id when configured ([#51](https://github.com/QuentinClyy/ocppd/pull/51))

### Fixes

- **tui**: show charging from the station state before the first meter sample ([#40](https://github.com/QuentinClyy/ocppd/pull/40))
- **core**: accept the reserved tag without authorize ([#41](https://github.com/QuentinClyy/ocppd/pull/41))
- **core**: unplug the car while the cable stays in the station ([#43](https://github.com/QuentinClyy/ocppd/pull/43))
- **core**: stop a 1.6 transaction with a tag of the same parent ([#44](https://github.com/QuentinClyy/ocppd/pull/44))
- **daemon**: use openssl for tls so long-lived csms certificates connect ([#48](https://github.com/QuentinClyy/ocppd/pull/48))
- **core**: wait for the reset before a 1.6 security profile upgrade ([#49](https://github.com/QuentinClyy/ocppd/pull/49))
- **core**: refuse a wildcard csms certificate on 1.6 unless allowed ([#50](https://github.com/QuentinClyy/ocppd/pull/50))
- **core**: refuse wildcard csms certificates on 2.0.1 and let the csms allow them ([#52](https://github.com/QuentinClyy/ocppd/pull/52))

### Docs

- **repo**: record new station behaviour and known gaps ([#53](https://github.com/QuentinClyy/ocppd/pull/53))

## [0.9.0](https://github.com/QuentinClyy/ocppd/releases/tag/v0.9.0) - 2026-12-26

### Features

- **core**: add voltage and current to meter samples ([#32](https://github.com/QuentinClyy/ocppd/pull/32))
- **tui**: show wire payloads and open a log line in full ([#33](https://github.com/QuentinClyy/ocppd/pull/33))
- **protocol** [v1.6]: every measurand
- **protocol** [v2.0.1]: every measurand
- **protocol** [v1.6]: clock-aligned and stop transaction meter values
- **protocol** [v1.6]: main meter on connector 0
- **protocol** [v2.0.1]: main meter on evse 0 and SendDuringIdle

### Fixes

- **protocol** [v2.0.1]: clock-aligned schedule only while accepted

### Performance

- **protocol** [v2.0.1]: value lists shared across stations
- **protocol** [v2.0.1]: device model names shared across stations ([#35](https://github.com/QuentinClyy/ocppd/pull/35))

## [0.8.1](https://github.com/QuentinClyy/ocppd/releases/tag/v0.8.1) - 2026-12-23

### Performance

- **repo**: sink csms with small buffers and a large backlog
- **tui**: constant work per daemon event ([#30](https://github.com/QuentinClyy/ocppd/pull/30))
- **daemon**: fast boots without client starvation ([#31](https://github.com/QuentinClyy/ocppd/pull/31))

### Docs

- **repo**: scale figures up to 100k stations

## [0.8.0](https://github.com/QuentinClyy/ocppd/releases/tag/v0.8.0) - 2026-12-23

### Features

- **daemon**: reply to commands with an id ([#23](https://github.com/QuentinClyy/ocppd/pull/23))
- **daemon**: add wire_log command to show wire + client writes perf ([#24](https://github.com/QuentinClyy/ocppd/pull/24))

### Refactors

- **tui**: reorganize tui ui dir ([#26](https://github.com/QuentinClyy/ocppd/pull/26))

### Docs

- **repo**: leaner documentation and more user friendly ([#25](https://github.com/QuentinClyy/ocppd/pull/25))

### Build and CI

- **repo**: bump script and workflow ([#27](https://github.com/QuentinClyy/ocppd/pull/27))
- **repo**: changelog, release with cargo-release and git-cliff ([#28](https://github.com/QuentinClyy/ocppd/pull/28))

## [0.7.2](https://github.com/QuentinClyy/ocppd/releases/tag/v0.7.2) - 2026-12-22

### Fixes

- **core**: fix suspended ev status on dc current + ramp at 6 a/s ([#22](https://github.com/QuentinClyy/ocppd/pull/22))

## [0.7.1](https://github.com/QuentinClyy/ocppd/releases/tag/v0.7.1) - 2026-12-22

### Fixes

- **tui**: remove computed colors

## [0.7.0](https://github.com/QuentinClyy/ocppd/releases/tag/v0.7.0) - 2026-12-21

### Features

- **core**: fault the 1.6 station itself on connector 0 ([#16](https://github.com/QuentinClyy/ocppd/pull/16))
- **core**: stop a 1.6 transaction when its tag is presented again ([#18](https://github.com/QuentinClyy/ocppd/pull/18))
- **core**: add a backup power setting that decides when a power cut stops transactions ([#17](https://github.com/QuentinClyy/ocppd/pull/17))
- **tui**: redesign the interface with terminal colours and huh forms ([#19](https://github.com/QuentinClyy/ocppd/pull/19))
- **daemon**: save the csms url and take a ws and a wss one ([#20](https://github.com/QuentinClyy/ocppd/pull/20))

### Fixes

- **core**: apply the tx default profile to the composite schedule without a transaction ([#13](https://github.com/QuentinClyy/ocppd/pull/13))
- **daemon**: forget a removed station after its queued events ([#14](https://github.com/QuentinClyy/ocppd/pull/14))
- **core**: report local list version -1 when disabled and 0 when empty ([#15](https://github.com/QuentinClyy/ocppd/pull/15))
- **core**: report the real sampled data max length on 1.6 dc stations ([#21](https://github.com/QuentinClyy/ocppd/pull/21))

## [0.6.0](https://github.com/QuentinClyy/ocppd/releases/tag/v0.6.0) - 2026-11-09

### Features

- **core**: add dc stations with improved charge ([#8](https://github.com/QuentinClyy/ocppd/pull/8))
- **protocol** [v1.6]: AuthorizeRemoteTxRequests ([#10](https://github.com/QuentinClyy/ocppd/pull/10))
- **core**: ac/dc charging from battery equations and electrical meter values ([#11](https://github.com/QuentinClyy/ocppd/pull/11))

### Fixes

- **tui**: allow copy pasting ([#9](https://github.com/QuentinClyy/ocppd/pull/9))
- **core**: add missing config keys ([#12](https://github.com/QuentinClyy/ocppd/pull/12))

## [0.5.0](https://github.com/QuentinClyy/ocppd/releases/tag/v0.5.0) - 2026-10-28

### Features

- **ocppd**: disconnect/connect stations + station provisioning ([#7](https://github.com/QuentinClyy/ocppd/pull/7))

### Fixes

- **tui**: log selection + vim motion ([#5](https://github.com/QuentinClyy/ocppd/pull/5))
- **core**: message ids from clock and counter ([#6](https://github.com/QuentinClyy/ocppd/pull/6))

## [0.4.0](https://github.com/QuentinClyy/ocppd/releases/tag/v0.4.0) - 2026-10-27

### Features

- **tui**: pane nav + popups with mouse support and restyle ([#2](https://github.com/QuentinClyy/ocppd/pull/2))
- **tui**: add station detail + config pop up ([#3](https://github.com/QuentinClyy/ocppd/pull/3))
- **tui**: filter the panes ([#4](https://github.com/QuentinClyy/ocppd/pull/4))

### Fixes

- **tui**: rework pane header display

### Refactors

- **repo**: one name per feature across the tree ([#1](https://github.com/QuentinClyy/ocppd/pull/1))

### Build and CI

- **github**: code quality push on main

## [0.3.1](https://github.com/QuentinClyy/ocppd/releases/tag/v0.3.1) - 2026-10-26

### Fixes

- **shell**: emit connection failure events
- **shell**: use secProfile from password + ws url

## [0.3.0](https://github.com/QuentinClyy/ocppd/releases/tag/v0.3.0) - 2026-10-26

### Features

- **shell**: command_rejected events
- **shell**: event hub + snapshot
- **shell**: --listen unix and tcp
- **tui**: attach to a daemon, q detaches
- **core**: shutdown stops transactions first
- **tui**: warn when the daemon is outdated
- **repo**: install.sh

### Docs

- **shell**: daemon, sockets, docker

### Build and CI

- **repo**: container image on GitHub Packages
- **repo**: release notes from commit subjects

## [0.2.0](https://github.com/QuentinClyy/ocppd/releases/tag/v0.2.0) - 2026-10-25

### Features

- **tui**: event log over an ocppd child
- **protocol** [v2.0.1]: meter sample event
- **tui**: fleet tree view + file split
- **tui**: driver keys, prompt, help, scrolling
- **tui**: spawn form, enter toggles stations
- **cli**: open the tui in a terminal, --json for lines
- **core**: remove command + default sampled values

### Docs

- **tui**: usage, keys and quick start

### Build and CI

- **ci**: bump actions
- **tui**: test + ship ocppd-tui, cache cargo test
- **repo**: v0.2.0

## [0.1.0](https://github.com/QuentinClyy/ocppd/releases/tag/v0.1.0) - 2026-10-25

### Features

- **wire**: parse + serialize OCPP-J frames
- **protocol** [v1.6]: boot + heartbeat
- **shell**: run stations over WS from spawn
- **protocol** [v1.6]: all message types + security ext
- **protocol** [v1.6]: transactions + mV with charge curve
- **shell**: route intents from stdin
- **protocol** [v1.6]: config store + get/change
- **protocol** [v1.6]: per-phase, offered + interval measurands
- **protocol** [v1.6]: remote start/stop, reset, unlock, availability
- **protocol** [v1.6]: swipe first + ConnectionTimeOut
- **core**: jitter heartbeat + reconnect delay
- **shell**: offline + reconnect backoff
- **protocol** [v1.6]: queue tx messages, replay after boot
- **protocol** [v1.6]: retry tx messages
- **protocol** [v1.6]: TriggerMessage
- **protocol** [v1.6]: reservations
- **protocol** [v1.6]: local auth list
- **protocol** [v1.6]: pre-auth from local list
- **protocol** [v1.6]: offline auth
- **protocol** [v1.6]: auth cache + ClearCache
- **protocol** [v1.6]: charging profiles
- **protocol** [v1.6]: composite schedule
- **protocol** [v1.6]: follow charging limit
- **protocol** [v1.6]: firmware update
- **protocol** [v1.6]: diagnostics upload
- **protocol** [v1.6]: security profiles, key, events
- **protocol** [v1.6]: log upload
- **protocol** [v1.6]: signed firmware
- **shell**: basic auth, sec profile 1
- **shell**: wss, sec profile 2
- **protocol** [v1.6]: certificate store + roots
- **protocol** [v1.6]: cp cert via SignCertificate
- **shell**: client cert, sec profile 3
- **wire**: precise OCPP-J errors + unknown fields
- **protocol** [v2.0.1]: skeleton
- **protocol** [v2.0.1]: device model, base report, reset
- **protocol** [v2.0.1]: tx start + stop
- **protocol** [v2.0.1]: sampled + aligned mV
- **protocol** [v2.0.1]: offline queue, retries, tx status
- **protocol** [v2.0.1]: remote start/stop, unlock, triggers, availability
- **protocol** [v2.0.1]: auth cache + local list
- **protocol** [v2.0.1]: sec profiles 1-2, password, sec events
- **protocol** [v2.0.1]: shared x509 + cert store
- **protocol** [v2.0.1]: GetLog + secure firmware
- **protocol** [v2.0.1]: customer info
- **protocol** [v2.0.1]: cs cert signing + renewal
- **protocol** [v2.0.1]: network profiles + profile upgrade
- **protocol** [v2.0.1]: SetChargingProfile + limits
- **protocol** [v2.0.1]: get + clear charging profiles
- **protocol** [v2.0.1]: composite schedule + remote start profile
- **protocol** [v2.0.1]: reservations + expiry
- **protocol** [v2.0.1]: reserve w/o evse, by connector type
- **protocol** [v2.0.1]: GetReport with criteria
- **protocol** [v2.0.1]: variable monitoring + NotifyEvent
- **protocol** [v2.0.1]: periodic monitors + level
- **protocol** [v2.0.1]: monitoring base + report
- **protocol** [v2.0.1]: display messages
- **protocol** [v2.0.1]: running + final cost, tariffs
- **protocol** [v2.0.1]: DataTransfer
- **protocol** [v2.0.1]: WebSocket pings
- **protocol**: refused CSMS cert sec event
- **core**: simulated connector faults
- **core**: simulated lock failures
- **core**: simulated power cut
- **core**: simulated transfer failures
- **protocol** [v2.0.1]: RetryBackOff reconnect
- **protocol** [v2.0.1]: energy transfer start + stopping idToken
- **cli**: help, version, exit codes
- **shell**: station model on spawn
- **shell**: spawn listed stations

### Performance

- **shell**: smaller socket buffers

### Refactors

- **core**: split version-free station
- **core**: group modules by concept
- **protocol** [v1.6]: group charge point by feature
- **core**: version-free events
- **protocol**: versions under protocol, v2.0.1 by block
- **protocol**: version-free charging schedule
- **protocol**: shared protocol logic

### Docs

- **readme**: 2.0.1 done, load + limits
- **cli**: opencli description
- **readme**: generic readme + docs dir
- **shell**: spawn model + stations
- **readme**: install from releases

### Build and CI

- **repo**: initial commit
- **license**: Apache-2.0
- **ci**: bump actions
- **repo**: vendored openssl feature + release profile
- **repo**: release binaries on tag

