package ui

import (
	"slices"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

var paneBindings = map[pane][]draw.Binding{
	fleetPane: {
		{Group: "moving", Keys: "j k", Help: "next / previous row, or ↑↓", Bar: "move"},
		{Group: "moving", Keys: "g G", Help: "first / last row"},
		{Group: "moving", Keys: "^d ^u", Help: "half a page down / up"},
		{Group: "moving", Keys: "enter", Help: "open / close station", Bar: "open"},
		{Group: "moving", Keys: "space", Help: "station details", Bar: "details"},
		{Group: "moving", Keys: "/", Help: "filter by id or OCPP version"},
		{Group: "driver", Keys: "p", Help: "plug in the default EV", Bar: "plug"},
		{Group: "driver", Keys: "P", Help: "plug in an EV you describe"},
		{Group: "driver", Keys: "a", Help: "present an id tag", Bar: "tag"},
		{Group: "driver", Keys: "s", Help: "stop the transaction", Bar: "stop"},
		{Group: "driver", Keys: "u", Help: "unplug", Bar: "unplug"},
		{Group: "driver", Keys: "f", Help: "fault the connector"},
		{Group: "driver", Keys: "c", Help: "clear the fault"},
		{Group: "driver", Keys: "x", Help: "power cut, then reboot"},
		{Group: "driver", Keys: "o", Help: "take offline / bring online"},
		{Group: "driver", Keys: "d", Help: "remove the station"},
	},
	logPane: {
		{Group: "moving", Keys: "j k", Help: "next / previous line, or ↑↓", Bar: "move"},
		{Group: "moving", Keys: "g G", Help: "oldest / newest line"},
		{Group: "moving", Keys: "^d ^u", Help: "half a page down / up"},
		{Group: "moving", Keys: "/", Help: "filter by text", Bar: "filter"},
		{Group: "copying", Keys: "V", Help: "select lines from here", Bar: "select"},
		{Group: "copying", Keys: "y", Help: "copy the selection, or this line", Bar: "copy"},
		{Group: "copying", Keys: "esc", Help: "drop the selection"},
	},
}

var globalBindings = []draw.Binding{
	{Group: "general", Keys: "n", Help: "spawn stations", Bar: "spawn"},
	{Group: "general", Keys: "drag", Help: "select and copy"},
	{Group: "general", Keys: "q", Help: "quit, stations keep running", Bar: "quit"},
	{Group: "general", Keys: "Q", Help: "stop the daemon"},
	{Group: "panes", Keys: "tab", Help: "log: this station / all", Bar: "log"},
	{Group: "panes", Keys: "^hjkl", Help: "focus the pane that way", Bar: "pane"},
	{Group: "panes", Keys: "z", Help: "zoom the pane / show both", Bar: "zoom"},
	{Group: "panes", Keys: "+ -", Help: "grow / shrink the pane"},
	{Group: "panes", Keys: "=", Help: "reset the split"},
}

func bindingsFor(p pane) []draw.Binding {
	return append(slices.Clone(paneBindings[p]), globalBindings...)
}
