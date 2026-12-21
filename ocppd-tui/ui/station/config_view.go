package station

import (
	"fmt"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

const (
	keyWidth    = 40
	keyRows     = 4
	readOnlyTip = "grey keys are read-only while the station is up · take it offline (o in details) to edit them"
)

func (p Screen) configLines(c Context) []string {
	isOnline := c.Station.Link == "up"
	settings := p.shown()
	row := min(p.config.row, max(len(settings)-1, 0))
	position := fmt.Sprintf("%d / %d  ", min(row+1, len(settings)), len(settings))
	lines := []string{draw.Split("  "+p.filterText(), draw.Dim.Render(position), c.Width), ""}

	rows := max(c.Rows-keyRows, 1)
	top := max(row-rows+1, 0)
	for index, s := range draw.Window(settings, top, rows) {
		if top+index == row {
			lines = append(lines, p.selectedSetting(s, isOnline, c.Width))
		} else {
			lines = append(lines, draw.Row(settingRow(s, isOnline)))
		}
	}
	return append(lines, "", "  "+p.note(settings, isOnline))
}

func (p Screen) filterText() string {
	if p.config.isFiltering {
		return p.config.filter.View()
	}
	if text := p.config.filter.Value(); text != "" {
		return draw.Accent.Render("> ") + text
	}
	return draw.Dim.Render("> filter keys")
}

func (p Screen) selectedSetting(s setting, isOnline bool, width int) string {
	if p.config.draft == nil {
		return draw.SelectedRow(settingRow(s, isOnline), width)
	}
	return "  " + draw.Bold.Render(draw.Fit(s.Key, keyWidth-2)) + p.config.draft.View() + draw.Dim.Render("   was "+draw.Dash(s.text()))
}

func settingRow(s setting, isOnline bool) []draw.Span {
	value := draw.Span{Text: s.text()}
	if s.Value == nil {
		value = draw.Span{Text: "write-only", Style: draw.Dim}
	}
	key := draw.Span{Text: "  " + draw.Fit(s.Key, keyWidth)}
	if !s.isEditable(isOnline) {
		key.Style, value.Style = draw.Dim, draw.Dim
	}
	return []draw.Span{key, value}
}

func (p Screen) note(shown []setting, isOnline bool) string {
	switch {
	case p.config.err != "":
		return draw.Bad.Render(p.config.err)
	case p.described.Station == "":
		return draw.Dim.Render("waiting for the station…")
	case len(shown) == 0:
		return draw.Dim.Render("no key matches")
	case isOnline:
		return draw.Dim.Render(readOnlyTip)
	}
	return ""
}
