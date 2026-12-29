package form

import (
	"fmt"
	"strconv"
	"strings"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

const dcEfficiency = 0.95

func (s *spawn) question() string {
	return "Spawn " + draw.Plural(s.total(), "station") + "?"
}

func (s *spawn) summary() string {
	current := "ac"
	if !s.IsAC {
		current = "dc"
	}
	connectors, _ := strconv.Atoi(or(s.Connectors, "1"))
	cable := "fixed cable"
	if !s.IsFixed {
		cable = "socket"
	}
	connect := "at once"
	if !s.IsOnline {
		connect = "offline"
	}
	phases, _ := strconv.Atoi(or(s.supply().Phases, "1"))
	return strings.Join([]string{
		"",
		fact("stations", s.names()),
		fact("model", strings.Join([]string{s.ocpp(), current, draw.Plural(connectors, "connector"), cable}, " · ")),
		fact("electrical", fmt.Sprintf("%s V × %s A on %s, %s",
			or(s.supply().Volts, "230"), or(s.supply().Amps, "32"), draw.Plural(phases, "phase"), s.power())),
		fact("connection", s.connectsTo()+", "+connect),
		"",
		s.line(),
	}, "\n")
}

func (s *spawn) connectsTo() string {
	switch {
	case s.Csms.isEmpty():
		return "the daemon's CSMS"
	case s.Csms.ws() == "":
		return s.Csms.wss()
	}
	return s.Csms.ws() + " and " + s.Csms.secure()
}

func fact(label, value string) string {
	return draw.Pad(label, labelWidth) + draw.Plain.Render(value)
}

func (s *spawn) names() string {
	if !s.IsNumbered {
		var ids []string
		for _, station := range s.Stations {
			ids = append(ids, station.ID)
		}
		return strings.Join(ids, ", ")
	}
	prefix := or(s.Prefix, "CP")
	if s.total() == 1 {
		return prefix + "1"
	}
	return fmt.Sprintf("%s1 to %s%d", prefix, prefix, s.total())
}

func (s *spawn) power() string {
	supply := s.supply()
	volts, _ := strconv.ParseFloat(or(supply.Volts, "230"), 64)
	phases, _ := strconv.ParseFloat(or(supply.Phases, "1"), 64)
	amps, _ := strconv.ParseFloat(or(supply.Amps, "32"), 64)
	grid := volts * phases * amps / 1000
	if s.IsAC {
		return fmt.Sprintf("%.1f kW", grid)
	}
	return fmt.Sprintf("%.1f kW from the grid, %.1f kW to the EV", grid, grid*dcEfficiency)
}

func (s *spawn) rating() string {
	if s.IsAC {
		return draw.Dim.Render("= " + s.power() + " per connector, line-to-neutral volts")
	}
	return draw.Dim.Render("= " + s.power() + " · always 3 phases")
}
