package ui

import (
	"strings"

	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/logpane"
)

func (m Model) logFilter() logpane.Filter {
	f := logpane.Filter{Text: m.filters[logPane].Value()}
	if !m.log.ByStation() {
		return f
	}
	if r, ok := m.selected(); ok {
		f.Station = m.fleet.Stations[r.Station].ID
	}
	return f
}

func (m Model) addLog(l logpane.Line) Model {
	m.log = m.log.Add(l, m.logFilter())
	return m
}

func (m Model) logKey(key string) (Model, tea.Cmd) {
	switch key {
	case "w":
		return m.toggleWireLog(), nil
	case "enter":
		return m.openLine(), nil
	}
	log, lines := m.log.Key(key, m.logFilter(), m.paneRows(logPane))
	m.log = log
	if lines == nil {
		return m, nil
	}
	m.notice = copied(len(lines))
	return m, tea.SetClipboard(strings.Join(lines, "\n"))
}

func copied(lines int) string {
	return draw.Plural(lines, "line") + " copied"
}

func (m Model) logPane(a area) []string {
	indent := "  "
	if a.x > 0 {
		indent = " "
	}
	selected := ""
	if r, ok := m.selected(); ok {
		selected = m.fleet.Stations[r.Station].ID
	}
	return m.log.View(m.logFilter(), logpane.Frame{
		Width:    a.width,
		Rows:     m.paneRows(logPane),
		Indent:   indent,
		Focused:  m.focus == logPane,
		Selected: selected,
		Wire:     m.wireLog,
	})
}
