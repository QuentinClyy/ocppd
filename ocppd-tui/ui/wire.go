package ui

import "encoding/json"

func (m Model) toggleWireLog() Model {
	m.wireLog = !m.wireLog
	line, _ := json.Marshal(map[string]any{"command": "wire_log", "on": m.wireLog})
	return m.sendLine(string(line))
}
