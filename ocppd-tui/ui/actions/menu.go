package actions

import (
	"slices"

	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/motion"
)

const (
	Rows      = 13
	headRows  = 2
	nameWidth = 21
)

type Menu struct {
	At     command.Target
	cursor int
}

func Open(s fleet.Station, connector int) Menu {
	menu := Menu{At: command.Target{Station: s.ID, Connector: connector}}
	menu.cursor = slices.IndexFunc(menu.list(s), func(a Action) bool { return a.blocked == "" })
	return menu
}

func (m Menu) list(s fleet.Station) []Action {
	return append(onConnector(m.At), onStation(s)...)
}

func (m Menu) Key(key string, s fleet.Station) (Menu, Action, bool) {
	list := m.list(s)
	if index, ok := motion.Move(key, m.cursor, len(list)-1, len(list)); ok {
		m.cursor = index
		return m, Action{}, false
	}
	picked := m.cursor
	if key != "enter" {
		picked = slices.IndexFunc(list, func(a Action) bool { return a.key == key })
	}
	if picked < 0 || list[picked].blocked != "" {
		return m, Action{}, false
	}
	m.cursor = picked
	return m, list[picked], true
}

func (m Menu) View(s fleet.Station, width, rows int) []string {
	connector, station := onConnector(m.At), onStation(s)
	lines := append([]string{"  " + draw.Dim.Render("connector")}, m.rows(connector, 0, width)...)
	lines = append(lines, "  "+draw.Dim.Render("station"))
	lines = append(lines, m.rows(station, len(connector), width)...)

	selected := m.cursor + 1
	if m.cursor >= len(connector) {
		selected++
	}
	room := max(rows-headRows, 0)
	title := " " + draw.Tag.Render(" actions ") + "  " + draw.Dim.Render(m.At.String())
	return append([]string{title, ""}, draw.Window(lines, max(selected-room+1, 0), room)...)
}

func (m Menu) rows(list []Action, first, width int) []string {
	lines := make([]string, len(list))
	for index, a := range list {
		if first+index == m.cursor {
			lines[index] = draw.SelectedRow(a.spans(), width-1)
		} else {
			lines[index] = draw.Row(a.spans())
		}
	}
	return lines
}

func (a Action) spans() []draw.Span {
	spans := []draw.Span{{Text: "    " + a.key + "  ", Style: draw.Accent}, {Text: draw.Pad(a.Name, nameWidth)}, {Text: a.effect, Style: draw.Dim}}
	if a.blocked != "" {
		spans[0].Style, spans[1].Style, spans[2].Text = draw.Dim, draw.Dim, a.blocked
	}
	return spans
}
