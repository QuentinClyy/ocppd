package ui

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/motion"
)

const helpHead = 2

func (m Model) helpLines() []string {
	if m.details != nil {
		return draw.HelpLines(m.details.Bindings(), nil, m.width)
	}
	return draw.HelpLines(shownBindings(m.focus), globalBindings, m.width)
}

func (m Model) helpScreen(rows int) []string {
	subject := "stations pane"
	switch {
	case m.details != nil:
		subject = m.details.ID()
	case m.focus == logPane:
		subject = "log pane"
	}
	header := []string{" " + draw.Tag.Render(" keys ") + "  " + draw.Dim.Render(subject), ""}
	return append(header, draw.Window(m.helpLines(), m.helpTop, max(rows-helpHead, 0))...)
}

func (m Model) helpKey(key string) Model {
	rows := m.height - footerRows - helpHead
	if top, ok := motion.Move(key, m.helpTop, len(m.helpLines())-rows, rows); ok {
		m.helpTop = top
		return m
	}
	switch key {
	case "esc", "?", "q":
		m.help, m.helpTop = false, 0
	}
	return m
}
