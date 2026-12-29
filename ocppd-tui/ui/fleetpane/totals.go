package fleetpane

import (
	"fmt"
	"strings"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

func (p Pane) Totals(s Shown) string {
	var charging, faulted, down, off int
	watts, sampled := 0.0, false
	for _, station := range s.Fleet.Stations {
		switch station.Link {
		case "down":
			down++
		case "off":
			off++
		}
		if station.Faulted {
			faulted++
		}
		for _, c := range station.Connectors {
			if isCharging(c) {
				charging++
				watts, sampled = watts+c.PowerW, sampled || c.Sampled
			}
			if c.Status == "Faulted" {
				faulted++
			}
		}
	}
	parts := []string{p.count(s)}
	if charging > 0 {
		parts = append(parts, draw.Good.Render(fmt.Sprintf("%d charging", charging)))
	}
	if sampled {
		parts = append(parts, fmt.Sprintf("%.1f kW", watts/1000))
	}
	if faulted > 0 {
		parts = append(parts, draw.Bad.Render(fmt.Sprintf("%d faulted", faulted)))
	}
	if down > 0 {
		parts = append(parts, draw.Bad.Render(fmt.Sprintf("%d down", down)))
	}
	if off > 0 {
		parts = append(parts, draw.Dim.Render(fmt.Sprintf("%d off", off)))
	}
	return "  " + strings.Join(parts, draw.Dim.Render(" · "))
}

func (p Pane) count(s Shown) string {
	count := draw.Plural(len(s.Fleet.Stations), "station")
	if s.Filter == "" {
		return count
	}
	shown := 0
	for _, r := range p.Rows(s) {
		if r.Connector == StationRow {
			shown++
		}
	}
	return fmt.Sprintf("%d of %s", shown, count) + draw.Dim.Render(" · ") + draw.Accent.Render("/"+s.Filter)
}
