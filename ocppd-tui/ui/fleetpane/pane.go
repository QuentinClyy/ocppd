package fleetpane

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/motion"
)

type Pane struct {
	cursor   int
	scroll   int
	expanded map[string]bool
}

type Shown struct {
	Fleet  fleet.Fleet
	Filter string
	Height int
}

func New() Pane {
	return Pane{expanded: map[string]bool{}}
}

func (p Pane) Cursor() int {
	return p.cursor
}

func (p Pane) Expanded(id string) bool {
	return p.expanded[id]
}

func (p Pane) Expand(id string) Pane {
	p.expanded[id] = true
	return p
}

func (p Pane) Forget(id string) Pane {
	delete(p.expanded, id)
	return p
}

func (p Pane) Rows(s Shown) []Row {
	return rows(s.Fleet, p.expanded, s.Filter)
}

func (p Pane) Selected(s Shown) (Row, bool) {
	visible := p.Rows(s)
	if len(visible) == 0 {
		return Row{}, false
	}
	return visible[min(p.cursor, len(visible)-1)], true
}

func (p Pane) Move(key string, s Shown) Pane {
	visible := p.Rows(s)
	if len(visible) == 0 {
		return p
	}
	p.cursor = min(p.cursor, len(visible)-1)
	current := visible[p.cursor]
	id := s.Fleet.Stations[current.Station].ID
	if index, ok := motion.Move(key, p.cursor, len(visible)-1, s.Height); ok {
		p.cursor = index
		return p
	}
	if key != "enter" {
		return p
	}
	if current.Connector != StationRow {
		p.cursor -= current.Connector + 1
		delete(p.expanded, id)
	} else {
		p.expanded[id] = !p.expanded[id]
	}
	return p
}

func (p Pane) Open(s Shown) Pane {
	r, ok := p.Selected(s)
	if !ok || r.Connector != StationRow {
		return p
	}
	station := s.Fleet.Stations[r.Station]
	if p.expanded[station.ID] && len(station.Connectors) > 0 {
		p.cursor = min(p.cursor, len(p.Rows(s))-1) + 1
	} else {
		p.expanded[station.ID] = true
	}
	return p
}

func (p Pane) Target(s Shown) (command.Target, bool) {
	r, ok := p.Selected(s)
	if !ok {
		return command.Target{}, false
	}
	station := s.Fleet.Stations[r.Station]
	at := command.Target{Station: station.ID}
	switch {
	case r.Connector != StationRow:
		at.Connector = station.Connectors[r.Connector].ID
	case len(station.Connectors) == 1:
		at.Connector = station.Connectors[0].ID
	}
	return at, true
}

func (p Pane) Top(s Shown) int {
	total := len(p.Rows(s))
	return draw.Follow(p.scroll, min(p.cursor, max(total-1, 0)), s.Height, total)
}

func (p Pane) Follow(s Shown) Pane {
	p.scroll = p.Top(s)
	return p
}

func (p Pane) Scroll(lines int, s Shown) Pane {
	total := len(p.Rows(s))
	if total == 0 || s.Height == 0 {
		return p
	}
	top := min(max(p.Top(s)+lines, 0), max(total-s.Height, 0))
	p.cursor = min(max(min(p.cursor, total-1), top), top+s.Height-1)
	p.scroll = top
	return p
}

func (p Pane) Click(index int, s Shown) Pane {
	total := len(p.Rows(s))
	clicked := p.Top(s) + index
	switch {
	case index < 0 || clicked >= total:
		return p
	case clicked == min(p.cursor, total-1):
		return p.Move("enter", s)
	}
	p.cursor = clicked
	return p
}
