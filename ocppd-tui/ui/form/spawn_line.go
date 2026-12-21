package form

import (
	"strconv"
	"strings"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
)

func (s *spawn) line() string {
	fields := map[string]any{"command": "spawn", "ocpp": s.ocpp()}
	if s.IsNumbered {
		fields["prefix"], fields["count"] = or(s.Prefix, "CP"), s.total()
		fillText(fields, "password", s.Password)
	} else {
		fields["stations"] = s.listed()
	}
	fillText(fields, "vendor", s.Vendor)
	fillText(fields, "model", s.Model)
	fillWhole(fields, "connectors", s.Connectors)
	fillNumber(fields, "voltage_v", s.supply().Volts, 1)
	fillNumber(fields, "max_current_a", s.supply().Amps, 1)
	if s.IsAC {
		fillWhole(fields, "phases", s.AC.Phases)
	} else {
		fields["current"] = "dc"
		fillNumber(fields, "max_output_a", s.DC.Output, 1)
	}
	fillText(fields, "csms", s.Csms)
	if !s.IsOnline {
		fields["connect"] = false
	}
	return command.Encode(fields)
}

func (s *spawn) supply() supply {
	if s.IsAC {
		return s.AC
	}
	return s.DC
}

func (s *spawn) ocpp() string {
	if s.IsV16 {
		return "1.6"
	}
	return "2.0.1"
}

func (s *spawn) listed() []map[string]string {
	var stations []map[string]string
	for line := range strings.Lines(s.Stations) {
		id, password, _ := strings.Cut(strings.TrimSpace(line), " ")
		if id == "" {
			continue
		}
		station := map[string]string{"id": id}
		if password = strings.TrimSpace(password); password != "" {
			station["password"] = password
		}
		stations = append(stations, station)
	}
	return stations
}

func (s *spawn) total() int {
	if !s.IsNumbered {
		return len(s.listed())
	}
	count, _ := strconv.Atoi(or(s.Count, "1"))
	return count
}
