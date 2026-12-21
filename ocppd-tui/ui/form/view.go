package form

import (
	"slices"
	"strings"

	"charm.land/bubbles/v2/key"
	"charm.land/huh/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/charmbracelet/x/ansi"
)

const headerPadding = 5

func (f *Form) IsPrompt() bool {
	return f.title == ""
}

func (f *Form) Lines() []string {
	lines := strings.Split(f.form.View(), "\n")
	if f.IsPrompt() {
		return lines
	}
	header := " " + draw.Tag.Render(" "+f.title+" ") + "  "
	if f.subject != "" {
		header += draw.Dim.Render(f.subject)
	}
	return append([]string{header + f.stepper(), ""}, lines...)
}

func (f *Form) stepper() string {
	at := f.at()
	var shown []string
	for index, s := range f.steps {
		if s.name == "" || index > 0 && f.steps[index-1].name == s.name {
			continue
		}
		switch {
		case s.name == f.steps[at].name:
			shown = append(shown, draw.Accent.Bold(true).Render("● "+s.name))
		case index < at:
			shown = append(shown, draw.Good.Render("✔ ")+draw.Dim.Render(s.name))
		default:
			shown = append(shown, draw.Dim.Render("○ "+s.name))
		}
	}
	if all := strings.Join(shown, "   "); ansi.StringWidth(all) <= f.width-len(f.title)-headerPadding {
		return all
	}
	return draw.Accent.Bold(true).Render("● " + f.steps[at].name)
}

func (f *Form) Hints() string {
	var hints []draw.Hint
	enter := "next"
	if f.isNested {
		enter = "run"
	}
	list, isList := f.form.GetFocusedField().(*stationList)
	if isList && !list.isBlank() {
		enter = "add"
	}
	switch f.form.GetFocusedField().(type) {
	case *huh.Confirm:
		hints = append(hints, draw.Hint{Keys: "h l", Action: "choose"})
	case *huh.Select[string]:
		hints = append(hints, draw.Hint{Keys: "j k", Action: "choose"})
	}
	if f.isLast() && (f.IsPrompt() || len(f.steps) > 1) {
		enter = f.enter
	}
	hints = append(hints, draw.Hint{Keys: "enter", Action: enter})
	if isList && list.draft == "" && len(*list.stations) > 0 {
		hints = append(hints, draw.Hint{Keys: "⌫", Action: "edit the last"})
	}
	if f.hasKey("y") {
		yes := "y"
		if f.hasKey("d") {
			yes = "d y"
		}
		hints = append(hints, draw.Hint{Keys: yes, Action: "yes"}, draw.Hint{Keys: "n", Action: "no"})
	}
	if f.hasKey("shift+tab") {
		hints = append(hints, draw.Hint{Keys: "⇧tab", Action: "previous"})
	}
	if f.skip != "" && (len(f.steps) == 1 || !f.isLast()) {
		hints = append(hints, draw.Hint{Keys: "^s", Action: f.skip})
	}
	if f.at() == 0 && !f.isNested {
		return draw.Hints(append(hints, draw.Hint{Keys: "esc", Action: "close"})...)
	}
	return draw.Hints(append(hints, draw.Hint{Keys: "esc", Action: "back"}, draw.Hint{Keys: "esc esc", Action: "close"})...)
}

func (f *Form) hasKey(pressed string) bool {
	return slices.ContainsFunc(f.form.GetFocusedField().KeyBinds(), func(b key.Binding) bool {
		return b.Enabled() && slices.Contains(b.Keys(), pressed)
	})
}
