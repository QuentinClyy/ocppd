package ui

import (
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/actions"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/form"
)

func (m Model) typeIn(msg tea.Msg) (Model, tea.Cmd, bool) {
	var cmd tea.Cmd
	switch {
	case m.form != nil:
		m, cmd = m.updateForm(msg)
	case m.filtering:
		m, cmd = m.updateFilter(msg)
	case m.actions != nil:
		m, cmd = m.updateActions(msg)
	case m.details != nil:
		m, cmd = m.updateDetails(msg)
	default:
		return m, nil, false
	}
	return m, cmd, true
}

func (m Model) key(msg tea.KeyPressMsg) (Model, tea.Cmd) {
	key := msg.String()
	m.notice = ""
	switch {
	case key == "ctrl+c":
		return m, tea.Quit
	case m.help:
		return m.helpKey(key), nil
	case m.reading != nil:
		return m.readingKey(key), nil
	case key == "?" && !m.isTyping():
		m.help = true
		return m, nil
	}
	if next, cmd, ok := m.typeIn(msg); ok {
		return next, cmd
	}
	switch key {
	case "q":
		return m, tea.Quit
	case "n":
		return m.ask(form.Spawn(m.csms, m.wss))
	case "S":
		return m.ask(form.Csms(m.csms, m.wss))
	case "Q":
		return m.askShutdown()
	case "tab", "shift+tab":
		m.focus = (m.focus + 1) % paneCount
	case "h", "left":
		m.log = m.log.ShowStation(false)
	case "l", "right":
		m.log = m.log.ShowStation(true)
	case "/":
		m.filtering = true
	case "z":
		m.zoomed = !m.zoomed
	case "+":
		m = m.grow(1)
	case "-":
		m = m.grow(-1)
	case "=":
		m.sideWidth, m.bottomRows = 0, 0
	default:
		if m.focus == logPane {
			return m.logKey(key)
		}
		return m.fleetKey(key)
	}
	return m, nil
}

func (m Model) isTyping() bool {
	return m.form != nil || m.filtering || m.details != nil && m.details.IsTyping()
}

func (m Model) fleetKey(key string) (Model, tea.Cmd) {
	at, ok := m.stations.Target(m.listed())
	if !ok {
		return m, nil
	}
	switch key {
	case "space":
		return m.openDetails(), nil
	case "d":
		return m.askRemoval(at.Station)
	case "x":
		return m.openActions(at), nil
	case "a", "P":
		switch {
		case at.Connector == 0:
			m.stations = m.stations.Open(m.listed())
			return m, nil
		case key == "a":
			return m.ask(form.IDTag(at))
		}
		return m.ask(form.Plug(at))
	case "p", "s", "u":
		line, ok := command.Driver(key, at)
		if !ok {
			m.stations = m.stations.Open(m.listed())
			return m, nil
		}
		return m.sendLine(line), nil
	}
	if actions.IsShortcut(key) {
		return m.openActions(at).actionKey(key)
	}
	m.stations = m.stations.Move(key, m.shown())
	return m, nil
}
