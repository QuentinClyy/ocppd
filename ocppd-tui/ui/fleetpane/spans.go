package fleetpane

import (
	"fmt"

	"charm.land/lipgloss/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

func (p Pane) row(f fleet.Fleet, r Row, c columns) []draw.Span {
	s := f.Stations[r.Station]
	if r.Connector == StationRow {
		return stationRowSpans(*s, p.expanded[s.ID], c)
	}
	return connectorRowSpans(s.Connectors[r.Connector], c)
}

func stationRowSpans(s fleet.Station, isExpanded bool, c columns) []draw.Span {
	marker := "▸ "
	if isExpanded {
		marker = "▾ "
	}
	if len(s.Connectors) == 0 {
		marker = "  "
	}
	status, style := summary(s)
	return []draw.Span{
		{Text: "  " + marker, Style: draw.Dim},
		{Text: draw.Fit(s.ID, c.name-3) + " "},
		{Text: draw.Pad(s.Ocpp, ocppWidth)},
		{Text: draw.Pad(draw.Dash(s.Link), linkWidth), Style: draw.StatusStyle(s.Link)},
		{Text: draw.Pad(draw.Dash(s.Boot), bootWidth), Style: draw.StatusStyle(s.Boot)},
		{Text: draw.Pad(status, statusWidth), Style: style},
		{Text: draw.PadLeft(stationKW(s), kwWidth)},
	}
}

func connectorRowSpans(connector fleet.Connector, c columns) []draw.Span {
	spans := []draw.Span{
		{Text: draw.Pad("      "+fmt.Sprint(connector.ID), 2+c.name+ocppWidth+linkWidth+bootWidth), Style: draw.Dim},
		{Text: draw.Pad(draw.Dash(connector.Status), statusWidth), Style: draw.StatusStyle(connector.Status)},
	}
	if !connector.Sampled {
		return append(spans, draw.Span{
			Text:  draw.PadLeft("—", kwWidth) + draw.Pad("", gapWidth) + draw.Pad("—", c.soc()) + draw.Dash(connector.Transaction),
			Style: draw.Dim,
		})
	}
	spans = append(spans, draw.Span{Text: draw.PadLeft(fmt.Sprintf("%.1f", connector.PowerW/1000), kwWidth) + draw.Pad("", gapWidth)})
	percent := fmt.Sprintf("%.0f%%", connector.Soc*100)
	if c.hasGauge {
		spans = append(spans, draw.Gauge(connector.Soc, gaugeCells)...)
		percent = draw.PadLeft(percent, 5)
	}
	return append(spans, draw.Span{Text: draw.Pad(percent, socWidth) + draw.Dash(draw.Tail(connector.Transaction, txDigits))})
}

func summary(s fleet.Station) (string, lipgloss.Style) {
	var faulted, charging, reserved int
	for _, c := range s.Connectors {
		switch {
		case c.Status == "Faulted":
			faulted++
		case isCharging(c):
			charging++
		case c.Status == "Reserved":
			reserved++
		}
	}
	switch {
	case s.Faulted:
		return "station fault", draw.Bad
	case faulted > 0:
		return fmt.Sprintf("%d faulted", faulted), draw.Bad
	case charging > 0:
		return fmt.Sprintf("%d charging", charging), draw.Good
	case reserved > 0:
		return fmt.Sprintf("%d reserved", reserved), draw.Accent
	}
	return "", draw.Plain
}

func isCharging(c fleet.Connector) bool {
	if c.ChargingState != "" {
		return c.ChargingState == "Charging"
	}
	return c.Sampled && c.PowerW > 0 || c.Status == "Charging" && c.Transaction != ""
}

func stationKW(s fleet.Station) string {
	total, isSampled := 0.0, false
	for _, c := range s.Connectors {
		if c.Sampled {
			total, isSampled = total+c.PowerW, true
		}
	}
	if !isSampled {
		return "—"
	}
	return fmt.Sprintf("%.1f", total/1000)
}
