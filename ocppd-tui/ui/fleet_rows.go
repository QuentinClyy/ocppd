package ui

import (
	"strings"

	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/motion"
)

const stationRow = -1

type row struct {
	station   int
	connector int
}

func rows(f fleet.Fleet, expanded map[string]bool, filter string) []row {
	var visible []row
	for index, s := range f.Stations {
		if !matches(s.ID+" "+s.Ocpp, filter) {
			continue
		}
		visible = append(visible, row{index, stationRow})
		if !expanded[s.ID] {
			continue
		}
		for connector := range s.Connectors {
			visible = append(visible, row{index, connector})
		}
	}
	return visible
}

func matches(text, filter string) bool {
	return strings.Contains(strings.ToLower(text), strings.ToLower(strings.TrimSpace(filter)))
}

func (m Model) visibleRows() []row {
	return rows(m.fleet, m.expanded, m.filters[fleetPane].Value())
}

func (m Model) selected() (row, bool) {
	visible := m.visibleRows()
	if len(visible) == 0 {
		return row{}, false
	}
	return visible[min(m.cursor, len(visible)-1)], true
}

func (m Model) move(key string) Model {
	visible := m.visibleRows()
	if len(visible) == 0 {
		return m
	}
	m.cursor = min(m.cursor, len(visible)-1)
	current := visible[m.cursor]
	s := m.fleet.Stations[current.station]
	if index, ok := motion.Move(key, m.cursor, len(visible)-1, m.paneRows(fleetPane)); ok {
		m.cursor = index
		return m
	}
	if key != "enter" {
		return m
	}
	if current.connector != stationRow {
		m.cursor -= current.connector + 1
		delete(m.expanded, s.ID)
	} else {
		m.expanded[s.ID] = !m.expanded[s.ID]
	}
	return m
}

func (m Model) open() Model {
	r, ok := m.selected()
	if !ok || r.connector != stationRow {
		return m
	}
	s := m.fleet.Stations[r.station]
	if m.expanded[s.ID] && len(s.Connectors) > 0 {
		m.cursor = min(m.cursor, len(m.visibleRows())-1) + 1
	} else {
		m.expanded[s.ID] = true
	}
	return m
}

func (m Model) target() (command.Target, bool) {
	r, ok := m.selected()
	if !ok {
		return command.Target{}, false
	}
	s := m.fleet.Stations[r.station]
	at := command.Target{Station: s.ID}
	switch {
	case r.connector != stationRow:
		at.Connector = s.Connectors[r.connector].ID
	case len(s.Connectors) == 1:
		at.Connector = s.Connectors[0].ID
	}
	return at, true
}

func (m Model) fleetTop() int {
	total := len(m.visibleRows())
	return draw.Follow(m.fleetScroll, min(m.cursor, max(total-1, 0)), m.paneRows(fleetPane), total)
}

func (m Model) scrollFleet(lines int) Model {
	total := len(m.visibleRows())
	height := m.paneRows(fleetPane)
	if total == 0 || height == 0 {
		return m
	}
	top := min(max(m.fleetTop()+lines, 0), max(total-height, 0))
	m.cursor = min(max(min(m.cursor, total-1), top), top+height-1)
	m.fleetScroll = top
	return m
}
