package logpane

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/filter"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/motion"
)

const Limit = 10000

type Filter struct {
	Station string
	Text    string
}

type Pane struct {
	lines      []Line
	calls      map[string]wireFrame
	heartbeats bool
	byStation  bool
	cursor     int
	offset     int
	anchor     int
	selecting  bool
}

func (p Pane) Lines() []Line {
	return p.lines
}

func (p Pane) Cursor() int {
	return p.cursor
}

func (p Pane) Offset() int {
	return p.offset
}

func (p Pane) Selecting() bool {
	return p.selecting
}

func (p Pane) ByStation() bool {
	return p.byStation
}

func (p Pane) ToggleHeartbeats() Pane {
	p.heartbeats = !p.heartbeats
	return p.Reset()
}

func (p Pane) ShowStation(byStation bool) Pane {
	if p.byStation == byStation {
		return p
	}
	p.byStation = byStation
	return p.Reset()
}

func (p Pane) Add(l Line, f Filter) Pane {
	p, l = p.named(l)
	p.lines = append(p.lines, l)
	if len(p.lines) > Limit {
		p.lines = p.lines[len(p.lines)-Limit:]
	}
	if !p.shows(l, f) {
		return p
	}
	if p.selecting {
		p.anchor++
	}
	if p.cursor > 0 || p.selecting {
		p.cursor++
		p.offset++
	}
	return p
}

func (p Pane) shows(l Line, f Filter) bool {
	return (f.Station == "" || l.Station == f.Station) && (f.Text == "" || filter.Matches(l.Full(), f.Text)) && p.showsWire(l)
}

func (p Pane) showsWire(l Line) bool {
	return p.heartbeats || !l.IsHeartbeat()
}

func (p Pane) Shown(f Filter) []Line {
	var shown []Line
	for _, l := range p.lines {
		if p.shows(l, f) {
			shown = append(shown, l)
		}
	}
	return shown
}

func (p Pane) Current(f Filter) (Line, bool) {
	shown := p.Shown(f)
	if p.cursor >= len(shown) {
		return Line{}, false
	}
	return shown[len(shown)-1-p.cursor], true
}

func (p Pane) Recent(station string, count int) []Line {
	var recent []Line
	for index := len(p.lines) - 1; index >= 0 && len(recent) < count; index-- {
		if l := p.lines[index]; l.Station == station && p.showsWire(l) {
			recent = append([]Line{l}, recent...)
		}
	}
	return recent
}

func (p Pane) Reset() Pane {
	p.cursor, p.offset, p.selecting = 0, 0, false
	return p
}

func (p Pane) Selection() (newest, oldest int) {
	if !p.selecting {
		return p.cursor, p.cursor
	}
	return min(p.anchor, p.cursor), max(p.anchor, p.cursor)
}

func (p Pane) clamp(offset, shown, rows int) int {
	return min(max(offset, 0), max(shown-rows, 0))
}

func (p Pane) Move(cursor int, f Filter, rows int) Pane {
	shown := len(p.Shown(f))
	p.cursor = min(max(cursor, 0), max(shown-1, 0))
	offset := min(p.clamp(p.offset, shown, rows), p.cursor)
	p.offset = p.clamp(max(offset, p.cursor-rows+1), shown, rows)
	return p
}

func (p Pane) Scroll(lines int, f Filter, rows int) Pane {
	shown := len(p.Shown(f))
	p.offset = p.clamp(p.clamp(p.offset, shown, rows)+lines, shown, rows)
	bottom := p.offset + max(rows, 1) - 1
	p.cursor = min(max(p.cursor, p.offset), bottom, max(shown-1, 0))
	return p
}

func (p Pane) Click(index int, f Filter, rows int) Pane {
	shown := len(p.Shown(f))
	clicked := max(shown-rows-p.clamp(p.offset, shown, rows), 0) + index
	if index < 0 || clicked >= shown {
		return p
	}
	return p.Move(shown-1-clicked, f, rows)
}

func (p Pane) Key(key string, f Filter, rows int) (Pane, []string) {
	last := len(p.Shown(f)) - 1
	if index, ok := motion.Move(key, last-p.cursor, last, rows); ok {
		return p.Move(last-index, f, rows), nil
	}
	switch key {
	case "V":
		p.selecting, p.anchor = !p.selecting, p.cursor
	case "esc":
		p.selecting = false
	case "y":
		return p.copy(f)
	case "H":
		return p.ToggleHeartbeats(), nil
	}
	return p, nil
}

func (p Pane) copy(f Filter) (Pane, []string) {
	shown := p.Shown(f)
	newest, oldest := p.Selection()
	oldest = min(oldest, len(shown)-1)
	if newest > oldest {
		return p, nil
	}
	var copied []string
	for _, l := range shown[len(shown)-1-oldest : len(shown)-newest] {
		copied = append(copied, l.Full())
	}
	p.selecting = false
	return p, copied
}
