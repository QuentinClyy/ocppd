package ui

import (
	"charm.land/bubbles/v2/textinput"
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

func (m Model) updateFilter(msg tea.Msg) (Model, tea.Cmd) {
	key := ""
	if pressed, ok := msg.(tea.KeyPressMsg); ok {
		key = pressed.String()
	}
	var cmd tea.Cmd
	switch key {
	case "enter":
		m.filtering = false
	case "esc":
		m.filters[m.focus], m.filtering = newFilter(), false
	default:
		m.filters[m.focus], cmd = m.filters[m.focus].Update(msg)
	}
	if m.focus == logPane {
		m = m.resetLog()
	}
	return m, cmd
}

func newFilter() textinput.Model {
	input := draw.NewInput("")
	input.Prompt = " "
	return input
}
