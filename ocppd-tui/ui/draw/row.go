package draw

import (
	"math"
	"strings"

	"charm.land/lipgloss/v2"
	"github.com/charmbracelet/x/ansi"
)

type Span struct {
	Text  string
	Style lipgloss.Style
}

func Row(spans []Span) string {
	var line strings.Builder
	for _, s := range spans {
		line.WriteString(s.Style.Render(s.Text))
	}
	return line.String()
}

func SelectedRow(spans []Span, width int) string {
	row := Tint.Bold(true)
	var line strings.Builder
	for _, s := range spans {
		line.WriteString(onTint(s.Style).Inherit(row).Render(s.Text))
	}
	shown := ansi.Truncate(line.String(), width, "")
	return shown + row.Render(strings.Repeat(" ", max(width-ansi.StringWidth(shown), 0)))
}

func onTint(style lipgloss.Style) lipgloss.Style {
	if style.GetForeground() == Dim.GetForeground() {
		return style.UnsetForeground()
	}
	return style
}

func Gauge(fraction float64, cells int) []Span {
	filled := min(max(int(math.Round(fraction*float64(cells))), 0), cells)
	return []Span{
		{strings.Repeat("━", filled), Accent},
		{strings.Repeat("━", cells-filled), Dim},
	}
}
