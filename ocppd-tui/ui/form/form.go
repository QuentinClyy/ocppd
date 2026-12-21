package form

import (
	"slices"
	"time"

	tea "charm.land/bubbletea/v2"
	"charm.land/huh/v2"
)

const (
	doubleEsc  = 400 * time.Millisecond
	headRows   = 2
	errorRows  = 2
	promptRows = 2
)

type step struct {
	name   string
	group  *huh.Group
	fields []huh.Field
}

func newStep(name string, fields ...huh.Field) step {
	return step{name: name, group: huh.NewGroup(fields...), fields: fields}
}

type Form struct {
	title    string
	subject  string
	steps    []step
	form     *huh.Form
	enter    string
	skip     string
	line     func() string
	width    int
	escaped  time.Time
	isNested bool
	closed   bool
}

func (f *Form) build(keys *huh.KeyMap) *Form {
	groups := make([]*huh.Group, len(f.steps))
	for index, s := range f.steps {
		groups[index] = s.group
	}
	f.form = huh.NewForm(groups...).WithTheme(huh.ThemeFunc(theme)).WithKeyMap(keys).WithShowHelp(false)
	return f
}

func (f *Form) Init(width, rows int) tea.Cmd {
	return tea.Batch(f.Resize(width, rows), f.form.Init())
}

func (f *Form) Resize(width, rows int) tea.Cmd {
	f.width = width
	if f.IsPrompt() {
		rows = promptRows
	} else {
		rows -= headRows + errorRows
	}
	f.form.WithWidth(max(width-indentation, 1)).WithHeight(max(rows, 1))
	_, cmd := f.form.Update(nil)
	return cmd
}

func (f *Form) Closed() bool {
	return f.closed || f.form.State != huh.StateNormal
}

func (f *Form) Line() string {
	if f.form.State != huh.StateCompleted {
		return ""
	}
	return f.line()
}

func (f *Form) Update(msg tea.Msg) tea.Cmd {
	if key, ok := msg.(tea.KeyPressMsg); ok {
		switch key.String() {
		case "esc":
			return f.back()
		case "alt+esc":
			f.closed = true
			return nil
		case "ctrl+s":
			return f.skipAhead()
		}
	}
	_, cmd := f.form.Update(msg)
	return cmd
}

func (f *Form) at() int {
	focused := f.form.GetFocusedField()
	return slices.IndexFunc(f.steps, func(s step) bool { return slices.Contains(s.fields, focused) })
}

func (f *Form) isLast() bool {
	return f.at() == len(f.steps)-1
}

func (f *Form) back() tea.Cmd {
	isDouble := time.Since(f.escaped) < doubleEsc
	f.escaped = time.Now()
	if f.at() == 0 || isDouble {
		f.closed = true
		return nil
	}
	return f.form.PrevGroup()
}

func (f *Form) skipAhead() tea.Cmd {
	if f.skip == "" {
		return nil
	}
	var cmd tea.Cmd
	for f.form.State == huh.StateNormal && (len(f.steps) == 1 || !f.isLast()) {
		at, field := f.at(), f.form.GetFocusedField()
		field.Blur()
		cmd = f.form.NextGroup()
		if f.form.State == huh.StateNormal && f.at() == at {
			return field.Focus()
		}
	}
	return cmd
}
