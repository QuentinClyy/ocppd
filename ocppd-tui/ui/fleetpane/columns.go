package fleetpane

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

const (
	margin     = 3
	minName    = 14
	maxName    = 24
	gaugeCells = 10
	txDigits   = 5
)

type columns struct {
	name     int
	hasGauge bool
}

const (
	ocppWidth   = 8
	linkWidth   = 7
	bootWidth   = 11
	statusWidth = 13
	kwWidth     = 6
	gapWidth    = 2
	socWidth    = 8
	txWidth     = 6
)

func (c columns) width() int {
	total := c.name + ocppWidth + linkWidth + bootWidth + statusWidth + kwWidth + gapWidth + socWidth + txWidth
	if c.hasGauge {
		total += gaugeCells
	}
	return total
}

func (c columns) soc() int {
	if c.hasGauge {
		return gaugeCells + socWidth
	}
	return socWidth
}

func (c columns) header() string {
	return draw.Pad("STATION", c.name) + draw.Pad("OCPP", ocppWidth) + draw.Pad("LINK", linkWidth) + draw.Pad("BOOT", bootWidth) +
		draw.Pad("STATUS", statusWidth) + draw.PadLeft("kW", kwWidth) + draw.Pad("", gapWidth) + draw.Pad("SOC", c.soc()) + draw.Pad("TX", txWidth)
}

func fleetColumns(f fleet.Fleet) columns {
	name := minName
	for _, s := range f.Stations {
		name = max(name, len([]rune(s.ID))+3)
	}
	return columns{name: min(name, maxName), hasGauge: true}
}

func columnsWithin(f fleet.Fleet, width int) columns {
	c := fleetColumns(f)
	c.hasGauge = c.width()+margin <= width
	return c
}

func Width(f fleet.Fleet) int {
	return fleetColumns(f).width() + margin
}
