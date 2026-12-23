package ui

import (
	"strings"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/charmbracelet/x/ansi"
)

func render(m Model) string {
	return strings.Join(m.sel.Highlight(frame(m)), "\n")
}

func frame(m Model) []string {
	rows := max(m.height-footerRows, 0)
	var prompt []string
	if m.asks() {
		rows = max(rows-promptRows, 0)
		prompt = append([]string{""}, m.form.Lines()...)
	}
	lines := draw.Fill(draw.Window(m.screen(rows), 0, rows), rows)
	lines = append(append(lines, prompt...), "", m.bar())
	for index, line := range lines {
		lines[index] = ansi.Truncate(line, m.width, "")
	}
	return lines
}

func (m Model) asks() bool {
	return m.form != nil && m.form.IsPrompt()
}

func (m Model) screen(rows int) []string {
	switch {
	case m.help:
		return m.helpScreen(rows)
	case m.reading != nil:
		return m.readingScreen(rows)
	case m.actions != nil && m.details != nil:
		return m.detailsWithActions(rows)
	case m.form != nil && !m.asks() && m.actions == nil:
		return m.form.Lines()
	case m.details != nil:
		return m.detailsScreen(rows)
	}
	return append([]string{m.header(), "", m.stations.Totals(m.listed()), ""}, m.body(m.layout())...)
}

func (m Model) header() string {
	left := " " + draw.Tag.Render(" ocppd ") + "  " + m.address()
	if !m.outdated() {
		return left
	}
	return draw.Split(left, draw.Warn.Render("daemon "+m.daemon+" ≠ "+m.expected+" · Q restarts")+"  ", m.width)
}

func (m Model) address() string {
	if m.csms == "" && m.wss == "" {
		return draw.Warn.Render("no csms yet · S sets it")
	}
	if m.csms == "" || m.wss == "" {
		return draw.Dim.Render(m.csms + m.wss)
	}
	return draw.Dim.Render(m.csms + " · " + m.wss)
}

func (m Model) body(l layout) []string {
	var panes [][]string
	for _, a := range l.areas {
		panes = append(panes, m.paneLines(a))
	}
	switch {
	case len(panes) == 1:
		return panes[0]
	case l.side:
		return besides(panes[0], panes[1])
	}
	return append(append(panes[0], ""), panes[1]...)
}

func besides(left, right []string) []string {
	lines := make([]string, len(left))
	for index := range left {
		lines[index] = left[index] + right[index]
	}
	return lines
}

func (m Model) paneLines(a area) []string {
	if a.pane == fleetPane {
		return m.fleetPane(a)
	}
	if m.actions != nil {
		return m.actionsPanel(a.width, a.height)
	}
	return m.logPane(a)
}

func (m Model) bar() string {
	switch {
	case m.notice != "":
		return "  " + draw.Good.Render("✔ ") + m.notice
	case m.form != nil:
		return m.form.Hints()
	case m.help, m.reading != nil:
		return draw.Hints(draw.Hint{Keys: "j k", Action: "scroll"}, draw.Hint{Keys: "esc", Action: "close"})
	case m.filtering:
		return "  " + draw.Accent.Render("/") + m.filters[m.focus].View() + "  " +
			draw.Hints(draw.Hint{Keys: "enter", Action: "keep"}, draw.Hint{Keys: "esc", Action: "clear"})
	case m.actions != nil:
		return draw.Hints(draw.Hint{Keys: "j k", Action: "move"}, draw.Hint{Keys: "enter", Action: "run, or press the letter"},
			draw.Hint{Keys: "esc", Action: "close"})
	case m.details != nil:
		return m.details.KeyBar(m.width)
	case m.log.Selecting():
		newest, oldest := m.log.Selection()
		return draw.Hints(draw.Hint{Keys: "j k", Action: "extend"},
			draw.Hint{Keys: "y", Action: "copy " + draw.Plural(oldest-newest+1, "line")}, draw.Hint{Keys: "esc", Action: "cancel"})
	}
	return draw.KeyBar(m.width, bindingsFor(m.focus))
}
