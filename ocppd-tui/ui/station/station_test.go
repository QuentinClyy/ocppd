package station

import (
	"strings"
	"time"

	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/charmbracelet/x/ansi"
)

const described = `{"station":"CP1","at":1,"kind":"station_described","ocpp":"1.6","vendor":"ACME","model":"WB22","firmware_version":"2.4.0","csms":"ws://csms/CP1","configuration":[` +
	`{"key":"HeartbeatInterval","readonly":false,"value":"300"},` +
	`{"key":"NumberOfConnectors","readonly":true,"value":"2"}]}`

func keyMsg(key string) tea.KeyPressMsg {
	codes := map[string]rune{"enter": tea.KeyEnter, "esc": tea.KeyEscape, "tab": tea.KeyTab, "backspace": tea.KeyBackspace}
	if code, ok := codes[key]; ok {
		return tea.KeyPressMsg{Code: code}
	}
	return tea.KeyPressMsg{Code: []rune(key)[0], Text: key}
}

func online() fleet.Station {
	var f fleet.Fleet
	f.Apply(`{"station":"CP1","at":1,"kind":"connected"}`)
	f.Apply(`{"station":"CP1","at":1,"kind":"status_changed","connector":1,"status":"Available"}`)
	f.Apply(`{"station":"CP1","at":1,"kind":"status_changed","connector":2,"status":"Available"}`)
	return *f.Stations[0]
}

func onCP1() Screen {
	p, _ := Open("CP1", 0)
	p, _ = p.Observe(described)
	return p
}

func press(p Screen, keys ...string) Result {
	r := Result{Screen: &p}
	for _, key := range keys {
		r = r.Screen.Update(keyMsg(key), online(), 20)
	}
	return r
}

func view(p Screen, width, rows int) string {
	lines := p.View(Context{Station: online(), Zone: time.UTC, Width: width, Rows: rows})
	return ansi.Strip(strings.Join(lines, "\n"))
}
