package form

import (
	"strconv"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
)

func (s *spawn) line() string {
	fields := map[string]any{"command": "spawn", "ocpp": s.ocpp()}
	if s.IsNumbered {
		fields["prefix"], fields["count"] = or(s.Prefix, "CP"), s.total()
		fillText(fields, "password", s.Password)
	} else {
		fields["stations"] = s.Stations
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
	if !s.IsFixed {
		fields["cable"] = "socket"
	}
	switch {
	case s.Csms.ws() != "" && s.Csms.wss() != "":
		fields["csms"] = map[string]string{"ws": s.Csms.ws(), "wss": s.Csms.wss()}
	case !s.Csms.isEmpty():
		fields["csms"] = s.Csms.plain()
	}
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

func (s *spawn) total() int {
	if !s.IsNumbered {
		return len(s.Stations)
	}
	count, _ := strconv.Atoi(or(s.Count, "1"))
	return count
}
