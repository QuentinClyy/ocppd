package form

import (
	"fmt"

	"charm.land/huh/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
)

type ev struct {
	capacity, soc, target, packV, acKW, acPhases, dcKW string
}

func Plug(at command.Target) *Form {
	var e ev
	page := newStep("", e.fieldset()...)
	page.group.Title("Describe the EV").Description(defaultsHint)
	f := &Form{
		title:   "plug in",
		subject: fmt.Sprintf("%s · connector %d", at.Station, at.Connector),
		steps:   []step{page},
		enter:   "plug in",
		skip:    "plug in",
		line:    func() string { return command.PlugIn(at, e.fields()) },
	}
	return f.build(keyMap())
}

func (e *ev) fieldset() []huh.Field {
	return []huh.Field{
		number("capacity kWh", "60", &e.capacity),
		number("soc %", "20", &e.soc),
		number("target %", "100", &e.target),
		number("pack V", "400", &e.packV),
		number("ac kW", "11", &e.acKW),
		whole("ac phases", "3", &e.acPhases),
		number("dc kW", "150", &e.dcKW),
	}
}

func (e *ev) fields() map[string]any {
	fields := map[string]any{}
	fillNumber(fields, "capacity_kwh", e.capacity, 1)
	fillNumber(fields, "soc", e.soc, 100)
	fillNumber(fields, "target_soc", e.target, 100)
	fillNumber(fields, "pack_v", e.packV, 1)
	fillNumber(fields, "ac_kw", e.acKW, 1)
	fillWhole(fields, "ac_phases", e.acPhases)
	fillNumber(fields, "dc_kw", e.dcKW, 1)
	return fields
}
