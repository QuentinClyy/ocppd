package ui

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/charmbracelet/x/ansi"
)

func (m Model) fleetPane(a area) []string {
	track := " "
	if a.x+a.width < m.width {
		track = draw.Dim.Render("│")
	}
	c := m.columnsWithin(a.width)
	visible := m.visibleRows()
	cursor := min(m.cursor, len(visible)-1)
	top := m.fleetTop()
	content := make([]string, m.paneRows(fleetPane))
	for index, r := range draw.Window(visible, top, len(content)) {
		if m.focus == fleetPane && top+index == cursor {
			content[index] = draw.SelectedRow(m.fleetRow(r, c), a.width-1)
		} else {
			content[index] = draw.Row(m.fleetRow(r, c))
		}
	}
	header := draw.Pad(ansi.Truncate("  "+draw.Dim.Render(c.header()), a.width-1, ""), a.width-1) + track
	return append([]string{header}, draw.Scrollbar(content, a.width, len(visible), top, track)...)
}
