package fleetpane

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/filter"
)

const StationRow = -1

type Row struct {
	Station   int
	Connector int
}

func rows(f fleet.Fleet, expanded map[string]bool, text string) []Row {
	var visible []Row
	for index, s := range f.Stations {
		if !filter.Matches(s.ID+" "+s.Ocpp, text) {
			continue
		}
		visible = append(visible, Row{index, StationRow})
		if !expanded[s.ID] {
			continue
		}
		for connector := range s.Connectors {
			visible = append(visible, Row{index, connector})
		}
	}
	return visible
}
