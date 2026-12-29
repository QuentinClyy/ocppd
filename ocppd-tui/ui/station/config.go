package station

import (
	"strings"

	"charm.land/bubbles/v2/textinput"
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/motion"
)

const (
	ocppSide = iota
	simulatorSide
)

type configView struct {
	side        int
	rows        [2]int
	filter      textinput.Model
	isFiltering bool
	draft       *textinput.Model
	err         string
}

const (
	csmsKey    = "csms"
	vendorsKey = "data_transfer_vendors"
)

func newConfig() configView {
	return configView{filter: draw.NewInput("")}
}

func (p Screen) settings(side int) []setting {
	if p.described.Station == "" {
		return nil
	}
	if side == ocppSide {
		return p.described.Configuration
	}
	csms := strings.TrimSuffix(p.described.Csms, "/"+p.id)
	vendors := strings.Join(p.described.DataTransferVendors, ", ")
	return []setting{
		{Key: csmsKey, Readonly: true, Value: &csms},
		{Key: vendorsKey, Value: &vendors},
	}
}

func (p Screen) shown(side int) []setting {
	filter := strings.ToLower(strings.TrimSpace(p.config.filter.Value()))
	var shown []setting
	for _, s := range p.settings(side) {
		if strings.Contains(strings.ToLower(s.Key), filter) {
			shown = append(shown, s)
		}
	}
	return shown
}

func (p Screen) row(side int) int {
	return min(p.config.rows[side], max(len(p.shown(side))-1, 0))
}

func (p Screen) picked() (setting, bool) {
	shown := p.shown(p.config.side)
	if len(shown) == 0 {
		return setting{}, false
	}
	return shown[p.row(p.config.side)], true
}

func (s setting) isEditable(online bool) bool {
	return !s.Readonly || !online
}

func (p Screen) configKey(key string, online bool, rows int) Result {
	side := p.config.side
	if row, ok := motion.Move(key, p.row(side), len(p.shown(side))-1, rows); ok {
		p.config.rows[side] = row
		return Result{Screen: &p}
	}
	s, ok := p.picked()
	switch key {
	case "tab", "shift+tab":
		p.config.side = simulatorSide - side
	case "/":
		p.config.isFiltering = true
	case "space":
		flipped, isBoolean := map[string]string{"true": "false", "false": "true"}[s.text()]
		if ok && isBoolean && s.isEditable(online) {
			return Result{Screen: &p, Send: []string{command.Configure(p.id, s.Key, flipped)}}
		}
	case "enter":
		if ok && s.isEditable(online) {
			draft := draw.NewInput(s.text())
			p.config.draft, p.config.err = &draft, ""
		}
	}
	return Result{Screen: &p}
}

func (p Screen) typeIn(msg tea.Msg) Result {
	key := ""
	if pressed, ok := msg.(tea.KeyPressMsg); ok {
		key = pressed.String()
	}
	if p.config.isFiltering {
		return p.filter(msg, key)
	}
	return p.edit(msg, key)
}

func (p Screen) filter(msg tea.Msg, key string) Result {
	var cmd tea.Cmd
	switch key {
	case "enter":
		p.config.isFiltering = false
	case "esc":
		side := p.config.side
		p.config = newConfig()
		p.config.side = side
	default:
		p.config.filter, cmd = p.config.filter.Update(msg)
		p.config.rows = [2]int{}
	}
	return Result{Screen: &p, Cmd: cmd}
}

func (p Screen) edit(msg tea.Msg, key string) Result {
	if key != "enter" && key != "esc" {
		draft, cmd := p.config.draft.Update(msg)
		p.config.draft = &draft
		return Result{Screen: &p, Cmd: cmd}
	}
	value := strings.TrimSpace(p.config.draft.Value())
	p.config.draft = nil
	s, ok := p.picked()
	switch {
	case key == "esc" || !ok:
		return Result{Screen: &p}
	case p.config.side == ocppSide:
		return Result{Screen: &p, Send: []string{command.Configure(p.id, s.Key, value)}}
	case s.Key == csmsKey:
		return Result{Screen: &p, Send: []string{command.SetCsms(p.id, value)}}
	}
	return Result{Screen: &p, Send: []string{command.SetDataTransferVendors(p.id, vendors(value))}}
}

func vendors(text string) []string {
	listed := []string{}
	for _, vendor := range strings.Split(text, ",") {
		if vendor = strings.TrimSpace(vendor); vendor != "" {
			listed = append(listed, vendor)
		}
	}
	return listed
}
