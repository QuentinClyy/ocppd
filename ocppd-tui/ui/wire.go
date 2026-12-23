package ui

import "encoding/json"

const (
	callType  = 2
	errorType = 4
)

type wireFrame struct {
	out    bool
	typeID int
	id     string
	action string
}

func parseWire(direction, raw string) (wireFrame, bool) {
	var frame []any
	if err := json.Unmarshal([]byte(raw), &frame); err != nil || len(frame) < 3 {
		return wireFrame{}, false
	}
	typeID, _ := frame[0].(float64)
	id, _ := frame[1].(string)
	w := wireFrame{out: direction == "out", typeID: int(typeID), id: id}
	if w.typeID == callType {
		w.action, _ = frame[2].(string)
	}
	return w, true
}

func (w wireFrame) label() string {
	arrow := "← "
	if w.out {
		arrow = "→ "
	}
	action := w.action
	if action == "" {
		action = "result"
	}
	if w.typeID == errorType {
		return arrow + action + " error"
	}
	return arrow + action
}

func (w wireFrame) stationCalls() bool {
	return w.out == (w.typeID == callType)
}

func (m Model) named(e entry) entry {
	if e.wire == nil {
		return e
	}
	w := *e.wire
	key := e.station + " csms"
	if w.stationCalls() {
		key = e.station + " station"
	}
	if w.typeID == callType {
		m.calls[key] = w
	} else if call, ok := m.calls[key]; ok && call.id == w.id {
		w.action = call.action
		delete(m.calls, key)
	}
	e.wire, e.kind = &w, w.label()
	return e
}

func (e entry) isHeartbeat() bool {
	return e.wire != nil && e.wire.action == "Heartbeat"
}

func (m Model) toggleWireLog() Model {
	m.wireLog = !m.wireLog
	line, _ := json.Marshal(map[string]any{"command": "wire_log", "on": m.wireLog})
	return m.sendLine(string(line))
}

func (m Model) wireTag() string {
	if m.heartbeats {
		return "wire, heartbeats"
	}
	return "wire"
}
