package ui

import (
	"encoding/json"

	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/form"
)

type greeting struct {
	Kind    string
	Csms    string
	Wss     string
	Version string
}

func parseGreeting(line string) (greeting, bool) {
	var parsed greeting
	if json.Unmarshal([]byte(line), &parsed) != nil || parsed.Kind != "daemon" {
		return greeting{}, false
	}
	return parsed, true
}

func (m Model) greet(g greeting) (Model, tea.Cmd) {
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
