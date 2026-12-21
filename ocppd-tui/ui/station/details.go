package station

import (
	"fmt"
	"strings"
	"time"

	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

const (
	factWidth  = 11
	wideScreen = 96
	wideGauge  = 24
	gauge      = 10
)

type Context struct {
	Station fleet.Station
	Recent  []string
	Zone    *time.Location
	Width   int
	Rows    int
}

func (p Screen) View(c Context) []string {
	header := []string{draw.Split(p.tabs(), state(c)+"  ", c.Width), ""}
	c.Rows -= len(header)
	if p.tab == configTab {
		return append(header, p.configLines(c)...)
	}
	return append(header, p.detailsLines(c)...)
}

func (p Screen) tabs() string {
	names := []string{" details ", " config "}
	for index := range names {
		if index == p.tab {
			names[index] = draw.Tint.Bold(true).Render(names[index])
		} else {
			names[index] = draw.Dim.Render(names[index])
		}
	}
	return " " + draw.Tag.Render(" "+p.id+" ") + "  " + strings.Join(names, " ")
}

func state(c Context) string {
	s := c.Station
	parts := []string{
		draw.Dash(s.Ocpp),
		draw.StatusStyle(s.Link).Render(draw.Dash(s.Link)),
		draw.StatusStyle(s.Boot).Render(draw.Dash(s.Boot)),
	}
	if s.Faulted {
		parts = append(parts, draw.Bad.Render("station fault"))
	}
	if s.Since != 0 {
		parts = append(parts, draw.Dim.Render("since ")+time.UnixMilli(s.Since).In(c.Zone).Format("15:04:05"))
	}
	return strings.Join(parts, draw.Dim.Render(" · "))
}

func (p Screen) detailsLines(c Context) []string {
	d := p.described
	lines := []string{
		fact("vendor", d.Vendor),
		fact("model", d.Model),
		fact("firmware", d.FirmwareVersion),
		fact("csms", d.Csms),
		"",
	}
	cells := gauge
	if c.Width >= wideScreen {
		cells = wideGauge
	}
	selected := min(p.connector, max(len(c.Station.Connectors)-1, 0))
	if len(c.Station.Connectors) == 0 {
		lines = append(lines, "  "+draw.Dim.Render("no connector reported yet"))
	} else {
		lines = append(lines, draw.Dim.Render("  "+draw.Pad("#", 5)+draw.Pad("STATUS", 12)+draw.PadLeft("kW", 8)+
			"   "+draw.Pad("SOC", cells+5)+draw.PadLeft("METER", 14)+"   TX"))
	}
	focused := len(lines) + selected
	for index, connector := range c.Station.Connectors {
		row := connectorRow(connector, cells)
		if index == selected {
			lines = append(lines, draw.SelectedRow(row, c.Width))
		} else {
			lines = append(lines, draw.Row(row))
		}
	}
	lines = append(lines, "", "  "+draw.Dim.Render("LAST EVENTS"))
	lines = append(lines, c.Recent...)
	return draw.Window(lines, max(focused-c.Rows+1, 0), c.Rows)
}

func fact(label, value string) string {
	return "  " + draw.Dim.Render(draw.Pad(label, factWidth)) + draw.Dash(value)
}

func connectorRow(c fleet.Connector, cells int) []draw.Span {
	row := []draw.Span{
		{Text: "  " + draw.Pad(fmt.Sprint(c.ID), 5)},
		{Text: draw.Pad(draw.Dash(c.Status), 12), Style: draw.StatusStyle(c.Status)},
	}
	if c.Sampled {
		row = append(row, draw.Span{Text: draw.PadLeft(fmt.Sprintf("%.1f", c.PowerW/1000), 8) + "   "})
		row = append(row, draw.Gauge(c.Soc, cells)...)
		row = append(row, draw.Span{Text: draw.PadLeft(fmt.Sprintf("%.0f%%", c.Soc*100), 5)})
	} else {
		row = append(row, draw.Span{Text: draw.PadLeft("—", 8) + "   " + draw.Pad("—", cells+5), Style: draw.Dim})
	}
	meter := draw.Span{Text: draw.PadLeft("—", 14), Style: draw.Dim}
	if c.MeterWh > 0 {
		meter = draw.Span{Text: draw.PadLeft(fmt.Sprintf("%.1f kWh", c.MeterWh/1000), 14)}
	}
	return append(row, meter, draw.Span{Text: "   " + draw.Dash(c.Transaction)})
}
