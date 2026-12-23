package logpane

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

func wireLine(station, clock string, event map[string]any) Line {
	direction, _ := event["direction"].(string)
	frame, _ := event["frame"].(string)
	l := Line{Station: station, Clock: clock, Kind: "wire", Text: frame}
	if w, ok := parseWire(direction, frame); ok {
		l.wire, l.Kind, l.IsAlarm = &w, w.label(), w.typeID == errorType
	}
	return l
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
