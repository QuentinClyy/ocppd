package ui

import (
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/actions"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

func (m Model) openActions(at command.Target) Model {
	if s, ok := m.station(at.Station); ok {
		menu := actions.Open(s, at.Connector)
		m.actions = &menu
	}
	return m
}

func (m Model) station(id string) (fleet.Station, bool) {
	for _, s := range m.fleet.Stations {
		if s.ID == id {
			return *s, true
		}
	}
	return fleet.Station{}, false
}

func (m Model) updateActions(msg tea.Msg) (Model, tea.Cmd) {
	pressed, ok := msg.(tea.KeyPressMsg)
	if !ok {
		return m, nil
	}
	return m.actionKey(pressed.String())
}

func (m Model) actionKey(key string) (Model, tea.Cmd) {
	if key == "esc" || key == "q" {
		m.actions = nil
		return m, nil
	}
	s, _ := m.station(m.actions.At.Station)
	menu, action, isPicked := m.actions.Key(key, s)
	m.actions = &menu
	if !isPicked {
		return m, nil
	}
	done := func(m Model) Model {
		m.actions = nil
		m.notice = action.Name + " sent to " + action.At.String()
		return m
	}
	if action.Ask != nil {
		m.accept = done
		return m.ask(action.Ask(action.At.Station))
	}
	return done(m).sendLine(action.Line), nil
}

func (m Model) actionsPanel(width, rows int) []string {
	lines := []string{}
	if m.form != nil {
		lines = m.form.Lines()
	} else {
		s, _ := m.station(m.actions.At.Station)
		lines = m.actions.View(s, width, rows)
	}
	return draw.Fill(draw.Window(lines, 0, rows), rows)
}

func (m Model) detailsWithActions(rows int) []string {
	panel := min(actions.Rows, rows)
	above := max(rows-panel-dividerRows, 0)
	lines := draw.Fill(draw.Window(m.detailsScreen(above), 0, above), rows-panel)
	return append(lines, m.actionsPanel(m.width, panel)...)
}

func (m Model) formSize() (int, int) {
	rows := m.height - footerRows
	if m.actions == nil {
		return m.width, rows
	}
	if m.details != nil {
		return m.width, min(actions.Rows, rows)
	}
	a, _ := m.layout().find(logPane)
	return a.width, a.height
}
