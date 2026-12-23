package ui

import (
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/filter"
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
		m.filters[m.focus], m.filtering = filter.New(), false
	default:
		m.filters[m.focus], cmd = m.filters[m.focus].Update(msg)
	}
	if m.focus == logPane {
		m.log = m.log.Reset()
	}
	return m, cmd
}
