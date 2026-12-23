package logpane

import "github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"

type Frame struct {
	Width    int
	Rows     int
	Indent   string
	Focused  bool
	Selected string
	Wire     bool
}

func (p Pane) View(f Filter, fr Frame) []string {
	margin := draw.Span{Text: fr.Indent}
	shown := p.Shown(f)
	content := make([]string, fr.Rows)
	top := max(len(shown)-len(content)-p.clamp(p.offset, len(shown), fr.Rows), 0)
	newest, oldest := p.Selection()
	for index, l := range draw.Window(shown, top, len(content)) {
		spans := append([]draw.Span{margin}, l.Spans()...)
		age := len(shown) - 1 - top - index
		if fr.Focused && age >= newest && age <= oldest {
			content[index] = draw.SelectedRow(spans, fr.Width-1)
		} else {
			content[index] = draw.Row(spans)
		}
	}
	return append([]string{fr.Indent + p.tabs(f, fr), ""}, draw.Scrollbar(content, fr.Width, len(shown), top, " ")...)
}

func (p Pane) tabs(f Filter, fr Frame) string {
	picked := draw.Tint.Bold(true)
	if fr.Focused {
		picked = draw.Tag
	}
	all, one := picked, draw.Dim
	if f.Station != "" {
		all, one = draw.Dim, picked
	}
	shown := all.Render(" all stations ")
	if fr.Selected != "" {
		shown += " " + one.Render(" "+fr.Selected+" ")
	}
	if fr.Wire {
		shown += "  " + draw.Accent.Render(p.wireTag())
	}
	if f.Text != "" {
		shown += "  " + draw.Accent.Render("/"+f.Text)
	}
	return shown
}

func (p Pane) wireTag() string {
	if p.heartbeats {
		return "wire, heartbeats"
	}
	return "wire"
}
