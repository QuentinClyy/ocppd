package logpane

import (
	"bytes"
	"encoding/json"
	"fmt"
	"maps"
	"slices"
	"strings"
	"time"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

type Line struct {
	Station string
	Clock   string
	Kind    string
	Text    string
	IsAlarm bool
	wire    *wireFrame
	raw     string
}

func Note(text string) Line {
	return Line{Text: text}
}

func Parse(raw string, zone *time.Location) Line {
	var event map[string]any
	if err := json.Unmarshal([]byte(raw), &event); err != nil {
		return Note(raw)
	}
	at, _ := event["at"].(float64)
	station, _ := event["station"].(string)
	kind, _ := event["kind"].(string)
	clock := time.UnixMilli(int64(at)).In(zone).Format("15:04:05")
	if kind == "wire" {
		return wireLine(station, clock, event)
	}
	var fields []string
	for _, key := range slices.Sorted(maps.Keys(event)) {
		if key != "at" && key != "station" && key != "kind" {
			fields = append(fields, key+"="+value(event[key]))
		}
	}
	return Line{
		Station: station,
		Clock:   clock,
		Kind:    kind,
		Text:    strings.Join(fields, " "),
		IsAlarm: kind == "connect_failed" || kind == "intent_rejected" || event["status"] == "Faulted",
	}
}

func value(field any) string {
	if s, ok := field.(string); ok {
		return s
	}
	encoded, err := json.Marshal(field)
	if err != nil {
		return fmt.Sprint(field)
	}
	return string(encoded)
}

func (l Line) Spans() []draw.Span {
	if l.Clock == "" {
		return []draw.Span{{Text: l.Text}}
	}
	return append([]draw.Span{{Text: l.Clock + "  ", Style: draw.Dim}, {Text: draw.Pad(l.Station, 10) + " "}}, l.Event()...)
}

func (l Line) Event() []draw.Span {
	kind := draw.Plain
	if l.IsAlarm {
		kind = draw.Bad
	}
	return []draw.Span{{Text: draw.Pad(l.Kind, 22) + " ", Style: kind}, {Text: l.Text}}
}

func (l Line) Full() string {
	if l.raw != "" {
		l.Text = l.raw
	}
	return l.String()
}

func (l Line) Document() string {
	if l.raw == "" {
		return l.Text
	}
	var indented bytes.Buffer
	if json.Indent(&indented, []byte(l.raw), "", "  ") != nil {
		return l.raw
	}
	return indented.String()
}

func (l Line) String() string {
	var line strings.Builder
	for _, s := range l.Spans() {
		line.WriteString(s.Text)
	}
	return line.String()
}
