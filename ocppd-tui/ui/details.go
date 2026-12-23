package ui

import (
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/station"
)

const recentLines = 3

func (m Model) openDetails() Model {
	r, ok := m.selected()
	if !ok {
		return m
	}
	opened, describe := station.Open(m.fleet.Stations[r.station].ID, max(r.connector, 0))
	m.details = &opened
	return m.sendLine(describe)
}

func (m Model) detailed() (fleet.Station, bool) {
	return m.station(m.details.ID())
}

func (m Model) updateDetails(msg tea.Msg) (Model, tea.Cmd) {
	s, ok := m.detailed()
	if !ok {
		m.details = nil
		return m, nil
	}
	r := m.details.Update(msg, s, m.height-bodyY-footerRows)
	m.details = r.Screen
	for _, line := range r.Send {
		m = m.sendLine(line)
	}
	if r.Actions != nil && r.Run != "" {
		return m.openActions(*r.Actions).actionKey(r.Run)
	}
	if r.Actions != nil {
		return m.openActions(*r.Actions), nil
	}
	if r.Form != nil {
		return m.ask(r.Form)
	}
	return m, r.Cmd
}

func (m Model) observe(line string) Model {
	if m.details == nil {
		return m
	}
	next, send := m.details.Observe(line)
	m.details = &next
	for _, line := range send {
		m = m.sendLine(line)
	}
	return m
}

func (m Model) detailsScreen(rows int) []string {
	s, _ := m.detailed()
	var recent []string
	for index := len(m.log) - 1; index >= 0 && len(recent) < recentLines; index-- {
		if e := m.log[index]; e.station == s.ID && m.showsWire(e) {
			spans := append([]draw.Span{{Text: "  " + e.clock + "  ", Style: draw.Dim}}, e.event()...)
			recent = append([]string{draw.Row(spans)}, recent...)
		}
	}
	return m.details.View(station.Context{Station: s, Recent: recent, Zone: m.zone, Width: m.width, Rows: rows})
}
