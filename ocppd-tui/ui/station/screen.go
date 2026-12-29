package station

import (
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/actions"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/form"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/motion"
)

const (
	detailsTab = iota
	configTab
)

type Screen struct {
	id        string
	connector int
	described description
	tab       int
	config    configView
}

type Result struct {
	Screen  *Screen
	Send    []string
	Form    *form.Form
	Actions *command.Target
	Run     string
	Cmd     tea.Cmd
}

func Open(id string, connector int) (Screen, string) {
	return Screen{id: id, connector: connector, config: newConfig()}, command.Describe(id)
}

func (p Screen) ID() string {
	return p.id
}

func (p Screen) IsTyping() bool {
	return p.tab == configTab && (p.config.draft != nil || p.config.isFiltering)
}

func (p Screen) Update(msg tea.Msg, s fleet.Station, rows int) Result {
	if p.IsTyping() {
		return p.typeIn(msg)
	}
	key, ok := msg.(tea.KeyPressMsg)
	if !ok {
		return Result{Screen: &p}
	}
	switch key.String() {
	case "esc", "q":
		return Result{}
	case "tab", "shift+tab":
		if p.tab == configTab {
			break
		}
		p.tab = configTab
		return Result{Screen: &p}
	case "h", "left":
		p.tab = detailsTab
		return Result{Screen: &p}
	case "l", "right":
		p.tab = configTab
		return Result{Screen: &p}
	}
	if p.tab == configTab {
		return p.configKey(key.String(), s.Link == "up", rows)
	}
	return p.detailsKey(key.String(), s, rows)
}

func (p Screen) detailsKey(key string, s fleet.Station, rows int) Result {
	last := len(s.Connectors) - 1
	if index, ok := motion.Move(key, min(p.connector, max(last, 0)), last, rows); ok {
		p.connector = index
		return Result{Screen: &p}
	}
	at := command.Target{Station: s.ID}
	if last >= 0 {
		at.Connector = s.Connectors[min(p.connector, last)].ID
	}
	switch key {
	case "x":
		return Result{Screen: &p, Actions: &at}
	case "a":
		if at.Connector > 0 {
			return Result{Screen: &p, Form: form.IDTag(at)}
		}
	case "P":
		if at.Connector > 0 {
			return Result{Screen: &p, Form: form.Plug(at)}
		}
	default:
		if actions.IsShortcut(key) {
			return Result{Screen: &p, Actions: &at, Run: key}
		}
		if line, ok := command.Driver(key, at); ok {
			return Result{Screen: &p, Send: []string{line}}
		}
	}
	return Result{Screen: &p}
}
