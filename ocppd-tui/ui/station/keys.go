package station

import (
	"slices"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/actions"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

var detailsBindings = []draw.Binding{
	{Group: "connectors", Keys: "j k", Help: "next / previous connector, or ↑↓", Bar: "connector"},
	{Group: "connectors", Keys: "g G", Help: "first / last connector"},
	{Group: "driver", Keys: "p", Help: "plug in the default EV", Bar: "plug"},
	{Group: "driver", Keys: "P", Help: "plug in an EV you describe"},
	{Group: "driver", Keys: "a", Help: "present an id tag", Bar: "tag"},
	{Group: "driver", Keys: "s", Help: "stop the transaction", Bar: "stop"},
	{Group: "driver", Keys: "u", Help: "unplug", Bar: "unplug"},
	{Group: "driver", Keys: "x", Help: "faults, offline, power cut and more", Bar: "actions"},
	{Group: "station", Keys: "h l", Help: "details / config, or tab", Bar: "tabs"},
	{Group: "station", Keys: "esc", Help: "back to the stations", Bar: "back"},
}

var configBindings = []draw.Binding{
	{Group: "keys", Keys: "j k", Help: "next / previous key, or ↑↓", Bar: "key"},
	{Group: "keys", Keys: "g G", Help: "first / last key"},
	{Group: "keys", Keys: "^d ^u", Help: "half a page down / up"},
	{Group: "keys", Keys: "/", Help: "filter the keys", Bar: "filter"},
	{Group: "keys", Keys: "space", Help: "flip a true / false value", Bar: "flip"},
	{Group: "keys", Keys: "enter", Help: "edit the value", Bar: "edit"},
	{Group: "keys", Keys: "tab", Help: "OCPP keys / simulator settings, or ⇧tab", Bar: "side"},
	{Group: "station", Keys: "h l", Help: "details / config", Bar: "tabs"},
	{Group: "station", Keys: "esc", Help: "back to the stations", Bar: "back"},
}

func (p Screen) Bindings() []draw.Binding {
	if p.tab == configTab {
		return configBindings
	}
	return append(slices.Clone(detailsBindings), actions.Shortcuts...)
}

func (p Screen) KeyBar(width int) string {
	switch {
	case p.IsTyping() && p.config.isFiltering:
		return draw.Hints(draw.Hint{Keys: "enter", Action: "keep"}, draw.Hint{Keys: "esc", Action: "clear"})
	case p.IsTyping():
		return draw.Hints(draw.Hint{Keys: "enter", Action: "apply"}, draw.Hint{Keys: "esc", Action: "cancel"})
	}
	return draw.KeyBar(width, p.Bindings())
}
