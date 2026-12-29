package command

import (
	"encoding/json"
	"fmt"
)

type Target struct {
	Station   string
	Connector int
}

func (t Target) String() string {
	if t.Connector == 0 {
		return t.Station
	}
	return fmt.Sprintf("%s · connector %d", t.Station, t.Connector)
}

var connectorCommands = map[string]string{
	"p": "plug_in",
	"s": "stop",
	"u": "unplug",
}

func Driver(key string, at Target) (string, bool) {
	name, ok := connectorCommands[key]
	if !ok || at.Connector == 0 {
		return "", false
	}
	return on(at, name), true
}

func on(at Target, name string) string {
	return Encode(map[string]any{"command": name, "station": at.Station, "connector": at.Connector})
}

func Fault(at Target) string {
	return on(at, "fault")
}

func ClearFault(at Target) string {
	return on(at, "clear_fault")
}

func BreakLock(at Target) string {
	return on(at, "lock_failure")
}

func UnplugEV(at Target) string {
	return on(at, "unplug_ev")
}

func SuspendEV(at Target) string {
	return on(at, "suspend_ev")
}

func ResumeEV(at Target) string {
	return on(at, "resume_ev")
}

func PowerCut(station string) string {
	return Encode(map[string]any{"command": "power_cut", "station": station})
}

func BackupPower(station string, hasBackup bool) string {
	return Encode(map[string]any{"command": "backup_power", "station": station, "backup": hasBackup})
}

func FailTransfer(station, stage string) string {
	return Encode(map[string]any{"command": "fail_transfer", "station": station, "stage": stage})
}

func Link(station string, held bool) string {
	if held {
		return Encode(map[string]any{"command": "connect", "station": station})
	}
	return Encode(map[string]any{"command": "disconnect", "station": station})
}

func SetCsms(station, url string) string {
	return Encode(map[string]any{"command": "set_csms", "station": station, "url": url})
}

func SetDataTransferVendors(station string, vendors []string) string {
	return Encode(map[string]any{"command": "set_data_transfer_vendors", "station": station, "vendors": vendors})
}

func SetDefaultCsms(ws, wss string) string {
	return Encode(map[string]any{"command": "set_default_csms", "url": map[string]string{"ws": ws, "wss": wss}})
}

func PlugIn(at Target, ev map[string]any) string {
	fields := map[string]any{"command": "plug_in", "station": at.Station, "connector": at.Connector}
	if len(ev) > 0 {
		fields["ev"] = ev
	}
	return Encode(fields)
}

func Authorize(at Target, idTag string) string {
	return Encode(map[string]any{"command": "authorize", "station": at.Station, "connector": at.Connector, "id_tag": idTag})
}

func Remove(station string) string {
	return Encode(map[string]any{"command": "remove", "station": station})
}

func Shutdown() string {
	return Encode(map[string]any{"command": "shutdown"})
}

func Describe(station string) string {
	return Encode(map[string]any{"command": "describe", "station": station})
}

func Configure(station, key, value string) string {
	return Encode(map[string]any{"command": "configure", "station": station, "key": key, "value": value})
}

func Encode(fields map[string]any) string {
	line, _ := json.Marshal(fields)
	return string(line)
}
