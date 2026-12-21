package ui

import (
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/form"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/motion"
)

func (m Model) typeIn(msg tea.Msg) (Model, tea.Cmd, bool) {
	var cmd tea.Cmd
	switch {
	case m.form != nil:
		m, cmd = m.updateForm(msg)
	case m.filtering:
		m, cmd = m.updateFilter(msg)
	case m.details != nil:
		m, cmd = m.updateDetails(msg)
	default:
		return m, nil, false
	}
	return m, cmd, true
}

func (m Model) key(msg tea.KeyPressMsg) (Model, tea.Cmd) {
	key := msg.String()
	m.copied = 0
	switch {
	case key == "ctrl+c":
		return m, tea.Quit
	case m.help:
		return m.helpKey(key), nil
	case key == "?" && !m.isTyping():
		m.help = true
		return m, nil
	}
	if next, cmd, ok := m.typeIn(msg); ok {
		return next, cmd
	}
	if direction, ok := focusKeys[key]; ok {
		return m.focusToward(direction), nil
	}
	switch key {
	case "q":
		return m, tea.Quit
	case "n":
		return m.ask(form.Spawn())
	case "Q":
		return m.askShutdown()
	case "tab":
		m.byStation = !m.byStation
		m = m.resetLog()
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
	at, ok := m.target()
	if !ok {
		return m, nil
	}
	switch key {
	case "space":
		return m.openDetails(), nil
	case "d":
		return m.askRemoval(at.Station)
	case "o":
		r, _ := m.selected()
		return m.sendLine(command.Link(at.Station, m.fleet.Stations[r.station].Held)), nil
	case "a", "P":
		switch {
		case at.Connector == 0:
			return m.open(), nil
		case key == "a":
			return m.ask(form.IDTag(at))
		}
		return m.ask(form.Plug(at))
	case "p", "s", "u", "f", "c", "x":
		line, ok := command.Driver(key, at)
		if !ok {
			return m.open(), nil
		}
		return m.sendLine(line), nil
	}
	return m.move(key), nil
}

func (m Model) logKey(key string) (Model, tea.Cmd) {
	last := len(m.shownLog()) - 1
	if index, ok := motion.Move(key, last-m.logCursor, last, m.paneRows(logPane)); ok {
		return m.moveLog(last - index), nil
	}
	switch key {
	case "V":
		m.isSelecting, m.logAnchor = !m.isSelecting, m.logCursor
	case "esc":
		m.isSelecting = false
	case "y":
		return m.copyLines(m.selection())
	}
	return m, nil
}
