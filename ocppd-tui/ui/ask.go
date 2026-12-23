package ui

import (
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/form"
)

func (m Model) ask(f *form.Form) (Model, tea.Cmd) {
	m.form = f
	return m, f.Init(m.formSize())
}

func (m Model) updateForm(msg tea.Msg) (Model, tea.Cmd) {
	cmd := m.form.Update(msg)
	if !m.form.Closed() {
		return m, cmd
	}
	line, accept := m.form.Line(), m.accept
	m.form, m.accept = nil, nil
	if line == "" {
		return m, nil
	}
	if accept != nil {
		m = accept(m)
	}
	return m.sendLine(line), nil
}

func (m Model) askRemoval(station string) (Model, tea.Cmd) {
	m.accept = func(m Model) Model {
		m.fleet.Remove(station)
		m.stations = m.stations.Forget(station)
		return m
	}
	return m.ask(form.Confirm("Remove "+station+"?", m.running(station), command.Remove(station), "d"))
}

func (m Model) running(station string) string {
	count := 0
	for _, s := range m.fleet.Stations {
		for _, c := range s.Connectors {
			if s.ID == station && c.Transaction != "" {
				count++
			}
		}
	}
	switch count {
	case 0:
		return ""
	case 1:
		return "1 transaction is running on it"
	}
	return draw.Plural(count, "transaction") + " are running on it"
}

func (m Model) askShutdown() (Model, tea.Cmd) {
	m.accept = func(m Model) Model {
		m.stopping = true
		return m
	}
	return m.ask(form.Confirm("Stop the daemon?", "every station stops with it", command.Shutdown()))
}
