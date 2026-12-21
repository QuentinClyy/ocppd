package station

import (
	"strings"

	"charm.land/bubbles/v2/textinput"
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/motion"
)

type configView struct {
	row         int
	filter      textinput.Model
	isFiltering bool
	draft       *textinput.Model
	err         string
}

const csmsKey = "csms"

func newConfig() configView {
	return configView{filter: draw.NewInput("")}
}

func (p Screen) settings() []setting {
	if p.described.Station == "" {
		return nil
	}
	csms := strings.TrimSuffix(p.described.Csms, "/"+p.id)
	return append([]setting{{Key: csmsKey, Readonly: true, Value: &csms}}, p.described.Configuration...)
}

func (p Screen) shown() []setting {
	filter := strings.ToLower(strings.TrimSpace(p.config.filter.Value()))
	var shown []setting
	for _, s := range p.settings() {
		if strings.Contains(strings.ToLower(s.Key), filter) {
			shown = append(shown, s)
		}
	}
	return shown
}

func (p Screen) picked() (setting, bool) {
	shown := p.shown()
	if len(shown) == 0 {
		return setting{}, false
	}
	return shown[min(p.config.row, len(shown)-1)], true
}

func (s setting) isEditable(online bool) bool {
	return !s.Readonly || !online
}

func (p Screen) configKey(key string, online bool, rows int) Result {
	last := len(p.shown()) - 1
	if row, ok := motion.Move(key, min(p.config.row, max(last, 0)), last, rows); ok {
		p.config.row = row
		return Result{Screen: &p}
	}
	s, ok := p.picked()
	switch key {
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
		p.config = newConfig()
	default:
		p.config.filter, cmd = p.config.filter.Update(msg)
		p.config.row = 0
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
	case s.Key == csmsKey:
		return Result{Screen: &p, Send: []string{command.SetCsms(p.id, value)}}
	}
	return Result{Screen: &p, Send: []string{command.Configure(p.id, s.Key, value)}}
}
