package ui

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/actions"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/fleetpane"
)

type pane int

const (
	fleetPane pane = iota
	logPane
	paneCount
)

const (
	bodyY          = 4
	footerRows     = 2
	promptRows     = 3
	dividerRows    = 1
	minPaneColumns = 20
)

type area struct {
	pane   pane
	x, y   int
	width  int
	height int
}

type layout struct {
	side  bool
	areas []area
}

func (m Model) layout() layout {
	l := m.split()
	if !m.zoomed || m.actions != nil {
		return l
	}
	return layout{side: l.side, areas: []area{{pane: m.focus, y: bodyY, width: m.width, height: m.bodyRows()}}}
}

func (m Model) split() layout {
	body := m.bodyRows()
	if draw.IsWide(m.width) {
		left := between(m.sideWidth, fleetpane.Width(m.fleet), minPaneColumns, m.width-minPaneColumns)
		return layout{side: true, areas: []area{
			{pane: fleetPane, y: bodyY, width: left, height: body},
			{pane: logPane, x: left, y: bodyY, width: m.width - left, height: body},
		}}
	}
	available := max(body-headRows(fleetPane)-dividerRows-headRows(logPane), 0)
	fallback := min(len(m.visibleRows()), max(available*2/3, 1), available)
	low := min(draw.MinPaneRows, available)
	fleetRows := between(m.bottomRows, fallback, low, max(available-draw.MinPaneRows, low))
	if m.actions != nil {
		fleetRows = min(fleetRows, max(available+headRows(logPane)-actions.Rows, low))
	}
	return layout{areas: []area{
		{pane: fleetPane, y: bodyY, width: m.width, height: headRows(fleetPane) + fleetRows},
		{pane: logPane, y: bodyY + headRows(fleetPane) + fleetRows + dividerRows, width: m.width, height: headRows(logPane) + available - fleetRows},
	}}
}

func (m Model) bodyRows() int {
	rows := m.height - bodyY - footerRows
	if m.asks() {
		rows -= promptRows
	}
	return max(rows, 0)
}

func headRows(p pane) int {
	if p == logPane {
		return 2
	}
	return 1
}

func between(value, fallback, low, high int) int {
	if value == 0 {
		return fallback
	}
	return min(max(value, low), high)
}

func (l layout) find(p pane) (area, bool) {
	for _, a := range l.areas {
		if a.pane == p {
			return a, true
		}
	}
	return area{}, false
}

func (l layout) at(x, y int) (area, bool) {
	for _, a := range l.areas {
		if x >= a.x && x < a.x+a.width && y >= a.y && y < a.y+a.height {
			return a, true
		}
	}
	return area{}, false
}

func (l layout) onDivider(x, y int) bool {
	if len(l.areas) != 2 {
		return false
	}
	first := l.areas[0]
	if l.side {
		return x == first.x+first.width-1 && y >= first.y && y < first.y+first.height
	}
	return y == first.y+first.height
}

func (m Model) paneRows(p pane) int {
	a, ok := m.layout().find(p)
	if !ok {
		return 0
	}
	return max(a.height-headRows(p), 0)
}
