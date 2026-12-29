package station

import (
	"fmt"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

const (
	keyWidth          = 40
	simulatorKeyWidth = 24
	simulatorWidth    = 56
	keyRows           = 4
	readOnlyTip       = "grey keys are read-only while the station is up · x, then o in details takes it offline"
)

func (p Screen) configLines(c Context) []string {
	isOnline := c.Station.Link == "up"
	side := p.config.side
	count := len(p.shown(side))
	position := fmt.Sprintf("%d / %d  ", min(p.row(side)+1, count), count)
	lines := []string{draw.Split("  "+p.filterText(), draw.Dim.Render(position), c.Width), ""}
	rows := max(c.Rows-keyRows, 2)
	simulatorRows := 1 + len(p.settings(simulatorSide))
	var body []string
	if draw.IsWide(c.Width) {
		ocpp := p.paneLines(ocppSide, c, c.Width-simulatorWidth, rows, draw.Dim.Render("│"))
		simulator := p.paneLines(simulatorSide, c, simulatorWidth, rows, " ")
		body = draw.Besides(ocpp, simulator)
	} else {
		ocppRows := max(rows-simulatorRows-1, min(draw.MinPaneRows, rows))
		if left := rows - ocppRows - 1; left > 1 {
			body = append(p.paneLines(ocppSide, c, c.Width, ocppRows, " "), "")
			body = append(body, p.paneLines(simulatorSide, c, c.Width, left, " ")...)
		} else {
			body = p.paneLines(side, c, c.Width, rows, " ")
		}
	}
	lines = append(lines, body...)
	return append(lines, "", "  "+p.note(isOnline))
}

func (p Screen) paneLines(side int, c Context, width, rows int, track string) []string {
	isOnline := c.Station.Link == "up"
	title := "  SIMULATOR   ocppd only, never sent to the CSMS"
	keys := simulatorKeyWidth
	if side == ocppSide {
		title, keys = "  OCPP "+c.Station.Ocpp, keyWidth
	}
	settings := p.shown(side)
	row := p.row(side)
	top := max(row-rows+2, 0)
	content := make([]string, max(rows-1, 0))
	for index, s := range draw.Window(settings, top, len(content)) {
		if side == p.config.side && top+index == row {
			content[index] = p.selectedSetting(s, isOnline, width-1, keys)
		} else {
			content[index] = draw.Row(settingRow(s, isOnline, keys))
		}
	}
	heading := draw.Fit(draw.Dim.Render(title), width-1) + track
	return append([]string{heading}, draw.Scrollbar(content, width, len(settings), top, track)...)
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

func (p Screen) selectedSetting(s setting, isOnline bool, width, keys int) string {
	if p.config.draft == nil {
		return draw.SelectedRow(settingRow(s, isOnline, keys), width)
	}
	return draw.Fit("  "+draw.Bold.Render(draw.Fit(s.Key, keys-2))+p.config.draft.View()+draw.Dim.Render("   was "+draw.Dash(s.text())), width)
}

func settingRow(s setting, isOnline bool, keys int) []draw.Span {
	value := draw.Span{Text: s.text()}
	if s.Value == nil {
		value = draw.Span{Text: "write-only", Style: draw.Dim}
	}
	key := draw.Span{Text: "  " + draw.Fit(s.Key, keys)}
	if !s.isEditable(isOnline) {
		key.Style, value.Style = draw.Dim, draw.Dim
	}
	return []draw.Span{key, value}
}

func (p Screen) note(isOnline bool) string {
	switch {
	case p.config.err != "":
		return draw.Bad.Render(p.config.err)
	case p.described.Station == "":
		return draw.Dim.Render("waiting for the station…")
	case len(p.shown(ocppSide))+len(p.shown(simulatorSide)) == 0:
		return draw.Dim.Render("no key matches")
	case isOnline:
		return draw.Dim.Render(readOnlyTip)
	}
	return ""
}
