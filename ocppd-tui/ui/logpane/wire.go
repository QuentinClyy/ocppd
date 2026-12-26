package logpane

import (
	"bytes"
	"encoding/json"
	"strings"
)

const (
	callType   = 2
	resultType = 3
	errorType  = 4
)

type wireFrame struct {
	out    bool
	typeID int
	id     string
	action string
}

func wireLine(station, clock string, event map[string]any) Line {
	direction, _ := event["direction"].(string)
	frame, _ := event["frame"].(string)
	l := Line{Station: station, Clock: clock, Kind: "wire", Text: oneRow(frame), raw: frame}
	var parts []json.RawMessage
	if err := json.Unmarshal([]byte(frame), &parts); err != nil || len(parts) < 3 {
		return l
	}
	w := parseWire(direction, parts)
	l.wire, l.Kind, l.IsAlarm = &w, w.label(), w.typeID == errorType
	if payload := w.payload(parts); payload != "" {
		l.Text = payload
	}
	return l
}

func parseWire(direction string, parts []json.RawMessage) wireFrame {
	w := wireFrame{out: direction == "out"}
	if json.Unmarshal(parts[0], &w.typeID) != nil || json.Unmarshal(parts[1], &w.id) != nil {
		return w
	}
	if w.typeID == callType && json.Unmarshal(parts[2], &w.action) != nil {
		w.action = ""
	}
	return w
}

func (w wireFrame) payload(parts []json.RawMessage) string {
	switch {
	case w.typeID == callType && len(parts) > 3:
		return oneRow(string(parts[3]))
	case w.typeID == resultType:
		return oneRow(string(parts[2]))
	case w.typeID == errorType && len(parts) > 3:
		return oneRow(string(parts[2])) + " " + oneRow(string(parts[3]))
	}
	return ""
}

func oneRow(text string) string {
	var compact bytes.Buffer
	if json.Compact(&compact, []byte(text)) == nil {
		return compact.String()
	}
	return strings.Join(strings.Fields(text), " ")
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

func (l Line) IsHeartbeat() bool {
	return l.wire != nil && l.wire.action == "Heartbeat"
}

func (p Pane) named(l Line) (Pane, Line) {
	if l.wire == nil {
		return p, l
	}
	if p.calls == nil {
		p.calls = map[string]wireFrame{}
	}
	w := *l.wire
	key := l.Station + " csms"
	if w.stationCalls() {
		key = l.Station + " station"
	}
	if w.typeID == callType {
		p.calls[key] = w
	} else if call, ok := p.calls[key]; ok && call.id == w.id {
		w.action = call.action
		delete(p.calls, key)
	}
	l.wire, l.Kind = &w, w.label()
	return p, l
}
