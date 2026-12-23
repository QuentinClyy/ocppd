package ui

import (
	"encoding/json"
	"fmt"
	"maps"
	"slices"
	"strings"
	"time"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

const logLimit = 10000

type entry struct {
	station string
	clock   string
	kind    string
	text    string
	isAlarm bool
	wire    *wireFrame
}

func (e entry) spans() []draw.Span {
	if e.clock == "" {
		return []draw.Span{{Text: e.text}}
	}
	return append([]draw.Span{{Text: e.clock + "  ", Style: draw.Dim}, {Text: draw.Pad(e.station, 10) + " "}}, e.event()...)
}

func (e entry) event() []draw.Span {
	kind := draw.Plain
	if e.isAlarm {
		kind = draw.Bad
	}
	return []draw.Span{{Text: draw.Pad(e.kind, 22) + " ", Style: kind}, {Text: e.text}}
}

func (e entry) line() string {
	var line strings.Builder
	for _, s := range e.spans() {
		line.WriteString(s.Text)
	}
	return line.String()
}

func logEntry(raw string, zone *time.Location) entry {
	var event map[string]any
	if err := json.Unmarshal([]byte(raw), &event); err != nil {
		return entry{text: raw}
	}
	at, _ := event["at"].(float64)
	station, _ := event["station"].(string)
	kind, _ := event["kind"].(string)
	clock := time.UnixMilli(int64(at)).In(zone).Format("15:04:05")
	if kind == "wire" {
		return wireEntry(station, clock, event)
	}
	var fields []string
	for _, key := range slices.Sorted(maps.Keys(event)) {
		if key != "at" && key != "station" && key != "kind" {
			fields = append(fields, key+"="+text(event[key]))
		}
	}
	return entry{
		station: station,
		clock:   clock,
		kind:    kind,
		text:    strings.Join(fields, " "),
		isAlarm: kind == "connect_failed" || kind == "intent_rejected" || event["status"] == "Faulted",
	}
}

func wireEntry(station, clock string, event map[string]any) entry {
	direction, _ := event["direction"].(string)
	frame, _ := event["frame"].(string)
	e := entry{station: station, clock: clock, kind: "wire", text: frame}
	if w, ok := parseWire(direction, frame); ok {
		e.wire, e.kind, e.isAlarm = &w, w.label(), w.typeID == errorType
	}
	return e
}

func text(value any) string {
	if s, ok := value.(string); ok {
		return s
	}
	encoded, err := json.Marshal(value)
	if err != nil {
		return fmt.Sprint(value)
	}
	return string(encoded)
}

func appendLog(log []entry, line entry) []entry {
	log = append(log, line)
	if len(log) > logLimit {
		return log[len(log)-logLimit:]
	}
	return log
}

func (m Model) addLog(line entry) Model {
	m.log = appendLog(m.log, line)
	if !m.showsLog(line) {
		return m
	}
	if m.isSelecting {
		m.logAnchor++
	}
	if m.logCursor > 0 || m.isSelecting {
		m.logCursor++
		m.logOffset++
	}
	return m
}

func (m Model) showLog(byStation bool) Model {
	if m.byStation == byStation {
		return m
	}
	m.byStation = byStation
	return m.resetLog()
}

func (m Model) logStation() string {
	r, ok := m.selected()
	if !m.byStation || !ok {
		return ""
	}
	return m.fleet.Stations[r.station].ID
}

func (m Model) showsLog(e entry) bool {
	station, filter := m.logStation(), m.filters[logPane].Value()
	return (station == "" || e.station == station) && (filter == "" || matches(e.line(), filter)) && m.showsWire(e)
}

func (m Model) shownLog() []entry {
	var shown []entry
	for _, e := range m.log {
		if m.showsLog(e) {
			shown = append(shown, e)
		}
	}
	return shown
}

func (m Model) showsWire(e entry) bool {
	return m.heartbeats || !e.isHeartbeat()
}
