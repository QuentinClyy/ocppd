package form

import (
	tea "charm.land/bubbletea/v2"
	"charm.land/huh/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

const inlineWidth = 40

type textField struct {
	*huh.Input
	label     string
	hint      string
	hintOf    func() string
	value     *string
	isFocused bool
	isInline  bool
}

func input(label, hint string, value *string) *textField {
	inner := huh.NewInput().Title(draw.Pad(label, labelWidth)).Placeholder(hint).Value(value).Inline(true)
	return &textField{Input: inner, label: label, hint: hint, value: value}
}

func (t *textField) derived(hint func() string, bindings any) *textField {
	t.hintOf = hint
	t.Input.PlaceholderFunc(hint, bindings)
	return t
}

func (t *textField) validated(check func(string) error) *textField {
	t.Input.Validate(check)
	return t
}

func (t *textField) Focus() tea.Cmd {
	t.isFocused = true
	return t.Input.Focus()
}

func (t *textField) Blur() tea.Cmd {
	t.isFocused = false
	return t.Input.Blur()
}

func (t *textField) Update(msg tea.Msg) (huh.Model, tea.Cmd) {
	_, cmd := t.Input.Update(msg)
	return t, cmd
}

func (t *textField) WithWidth(width int) huh.Field {
	t.isInline = width >= inlineWidth
	t.Input.Inline(t.isInline).WithWidth(max(width, 10))
	return t
}

func (t *textField) View() string {
	if t.isFocused {
		return t.Input.View()
	}
	value := *t.value
	if value == "" && t.hintOf != nil {
		value = draw.Dim.Render(t.hintOf())
	} else if value == "" {
		value = draw.Dim.Render(t.hint)
	}
	if t.isInline {
		return "   " + draw.Dim.Render(draw.Pad(t.label, labelWidth)+"> ") + value
	}
	return "   " + draw.Dim.Render(t.label) + "\n   " + draw.Dim.Render("> ") + value
}
