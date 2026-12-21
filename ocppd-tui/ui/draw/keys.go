package draw

import (
	"strings"

	"github.com/charmbracelet/x/ansi"
)

type Binding struct {
	Group string
	Keys  string
	Help  string
	Bar   string
}

type Hint struct{ Keys, Action string }

func (h Hint) render() string {
	return h.Keys + Dim.Render(" "+h.Action)
}

var separator = " · "

func Hints(hints ...Hint) string {
	shown := make([]string, len(hints))
	for index, h := range hints {
		shown[index] = h.render()
	}
	return "  " + strings.Join(shown, Dim.Render(separator))
}

func KeyBar(width int, bindings []Binding) string {
	help := Hint{"?", "keys"}
	var hints []Hint
	for _, b := range bindings {
		if b.Bar == "" {
			continue
		}
		longer := append(hints[:len(hints):len(hints)], Hint{b.Keys, b.Bar})
		if ansi.StringWidth(Hints(append(longer, help)...)) > width {
			break
		}
		hints = longer
	}
	return Hints(append(hints, help)...)
}

const (
	helpColumn = 48
	keysWidth  = 10
)

func HelpLines(left, right []Binding, width int) []string {
	first, second := helpColumnLines(left), helpColumnLines(right)
	if width < 2*helpColumn {
		if len(second) > 0 {
			first = append(append(first, ""), second...)
		}
		return first
	}
	rows := max(len(first), len(second))
	first, second = Fill(first, rows), Fill(second, rows)
	for index := range first {
		first[index] = Pad(first[index], helpColumn) + second[index]
	}
	return first
}

func helpColumnLines(bindings []Binding) []string {
	var lines []string
	group := ""
	for _, b := range bindings {
		if b.Group != group {
			if group != "" {
				lines = append(lines, "")
			}
			group = b.Group
			lines = append(lines, "  "+Dim.Render(group))
		}
		lines = append(lines, "  "+Pad(b.Keys, keysWidth)+Dim.Render(b.Help))
	}
	return lines
}
