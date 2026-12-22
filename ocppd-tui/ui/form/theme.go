package form

import (
	"charm.land/huh/v2"
	"charm.land/lipgloss/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

const (
	labelWidth  = 14
	indentation = 3
)

func theme(isDark bool) *huh.Styles {
	t := huh.ThemeBase(isDark)
	indent := lipgloss.NewStyle().PaddingLeft(indentation)

	t.FieldSeparator = lipgloss.NewStyle().SetString("\n")
	t.Group.Title = indent.Bold(true)
	t.Group.Description = indent.Inherit(draw.Dim)

	base := lipgloss.NewStyle().MarginLeft(1).PaddingLeft(1).BorderLeft(true)
	t.Focused.Base = base.BorderStyle(lipgloss.NormalBorder()).BorderForeground(lipgloss.Cyan)
	t.Focused.Title = draw.Accent.Bold(true)
	t.Focused.Description = draw.Dim
	t.Focused.ErrorIndicator = lipgloss.NewStyle()
	t.Focused.ErrorMessage = indent.Inherit(draw.Bad)
	t.Focused.FocusedButton = chip(draw.Tag)
	t.Focused.BlurredButton = chip(draw.Dim.UnsetBold())
	t.Focused.SelectSelector = draw.Accent.SetString("● ")
	t.Focused.SelectedOption = draw.Plain
	t.Focused.UnselectedOption = draw.Dim
	t.Focused.TextInput.Prompt = draw.Accent
	t.Focused.TextInput.Placeholder = draw.Dim

	t.Blurred = t.Focused
	t.Blurred.Base = base.BorderStyle(lipgloss.HiddenBorder())
	t.Blurred.Card = t.Blurred.Base
	t.Blurred.Title = draw.Dim
	t.Blurred.FocusedButton = chip(draw.Tint)
	t.Blurred.TextInput.Prompt = draw.Dim
	return t
}

func chip(style lipgloss.Style) lipgloss.Style {
	return style.Padding(0, 1).MarginRight(1)
}
