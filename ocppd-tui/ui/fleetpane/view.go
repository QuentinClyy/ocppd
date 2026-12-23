package fleetpane

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/charmbracelet/x/ansi"
)

type Frame struct {
	Width   int
	Track   string
	Focused bool
}

func (p Pane) View(s Shown, fr Frame) []string {
	c := columnsWithin(s.Fleet, fr.Width)
	visible := p.Rows(s)
	cursor := min(p.cursor, len(visible)-1)
	top := p.Top(s)
	content := make([]string, s.Height)
	for index, r := range draw.Window(visible, top, len(content)) {
		if fr.Focused && top+index == cursor {
			content[index] = draw.SelectedRow(p.row(s.Fleet, r, c), fr.Width-1)
		} else {
			content[index] = draw.Row(p.row(s.Fleet, r, c))
		}
	}
	header := draw.Pad(ansi.Truncate("  "+draw.Dim.Render(c.header()), fr.Width-1, ""), fr.Width-1) + fr.Track
	return append([]string{header}, draw.Scrollbar(content, fr.Width, len(visible), top, fr.Track)...)
}
