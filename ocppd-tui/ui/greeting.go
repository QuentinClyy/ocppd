package ui

import (
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ocppd"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/form"
)

func (m Model) greet(g ocppd.Greeting) (Model, tea.Cmd) {
	isFirst := m.daemon == ""
	isChanged := g.Csms != m.csms || g.Wss != m.wss
	m.csms, m.wss, m.daemon = g.Csms, g.Wss, g.Version
	switch {
	case isFirst && m.csms == "" && m.wss == "" && m.form == nil:
		return m.ask(form.Csms("", ""))
	case !isFirst && isChanged:
		m.notice = "csms saved · new stations use it"
	}
	return m, nil
}
