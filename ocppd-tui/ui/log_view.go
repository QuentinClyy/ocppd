package ui

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

func (m Model) logPane(a area) []string {
	margin := draw.Span{Text: "  "}
	if a.x > 0 {
		margin.Text = " "
	}
	log := m.shownLog()
	content := make([]string, m.paneRows(logPane))
	top := max(len(log)-len(content)-m.clampLog(m.logOffset), 0)
	newest, oldest := m.selection()
	for index, e := range draw.Window(log, top, len(content)) {
		spans := append([]draw.Span{margin}, e.spans()...)
		age := len(log) - 1 - top - index
		if m.focus == logPane && age >= newest && age <= oldest {
			content[index] = draw.SelectedRow(spans, a.width-1)
		} else {
			content[index] = draw.Row(spans)
		}
	}
	return append([]string{margin.Text + m.logTabs(), ""}, draw.Scrollbar(content, a.width, len(log), top, " ")...)
}

func (m Model) logTabs() string {
	picked := draw.Tint.Bold(true)
	if m.focus == logPane {
		picked = draw.Tag
	}
	all, one := picked, draw.Dim
	if m.logStation() != "" {
		all, one = draw.Dim, picked
	}
	tabs := all.Render(" all stations ")
	if r, ok := m.selected(); ok {
		tabs += " " + one.Render(" "+m.fleet.Stations[r.station].ID+" ")
	}
	if m.wireLog {
		tabs += "  " + draw.Accent.Render(m.wireTag())
	}
	if filter := m.filters[logPane].Value(); filter != "" {
		tabs += "  " + draw.Accent.Render("/"+filter)
	}
	return tabs
}
