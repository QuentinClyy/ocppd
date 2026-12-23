package ui

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/fleetpane"
)

func (m Model) listed() fleetpane.Shown {
	return fleetpane.Shown{Fleet: m.fleet, Filter: m.filters[fleetPane].Value()}
}

func (m Model) shown() fleetpane.Shown {
	s := m.listed()
	s.Height = m.paneRows(fleetPane)
	return s
}

func (m Model) visibleRows() []fleetpane.Row {
	return m.stations.Rows(m.listed())
}

func (m Model) selected() (fleetpane.Row, bool) {
	return m.stations.Selected(m.listed())
}

func (m Model) fleetTop() int {
	return m.stations.Top(m.shown())
}

func (m Model) fleetPane(a area) []string {
	track := " "
	if a.x+a.width < m.width {
		track = draw.Dim.Render("│")
	}
	return m.stations.View(m.shown(), fleetpane.Frame{Width: a.width, Track: track, Focused: m.focus == fleetPane})
}
