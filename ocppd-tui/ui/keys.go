package ui

import (
	"slices"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/actions"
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
		{Group: "driver", Keys: "x", Help: "faults, offline, power cut and more", Bar: "actions"},
		{Group: "driver", Keys: "dd", Help: "remove the station"},
	},
	logPane: {
		{Group: "moving", Keys: "j k", Help: "next / previous line, or ↑↓", Bar: "move"},
		{Group: "moving", Keys: "g G", Help: "oldest / newest line"},
		{Group: "moving", Keys: "^d ^u", Help: "half a page down / up"},
		{Group: "moving", Keys: "/", Help: "filter by text", Bar: "filter"},
		{Group: "moving", Keys: "enter", Help: "read the whole line", Bar: "read"},
		{Group: "copying", Keys: "V", Help: "select lines from here", Bar: "select"},
		{Group: "copying", Keys: "y", Help: "copy the selection, or this line", Bar: "copy"},
		{Group: "copying", Keys: "esc", Help: "drop the selection"},
		{Group: "wire", Keys: "w", Help: "show / hide the OCPP frames", Bar: "wire"},
		{Group: "wire", Keys: "H", Help: "show / hide heartbeat frames"},
	},
}

var globalBindings = []draw.Binding{
	{Group: "general", Keys: "n", Help: "spawn stations", Bar: "spawn"},
	{Group: "general", Keys: "S", Help: "csms address"},
	{Group: "general", Keys: "drag", Help: "select and copy"},
	{Group: "general", Keys: "q", Help: "quit, stations keep running", Bar: "quit"},
	{Group: "general", Keys: "Q", Help: "stop the daemon"},
	{Group: "panes", Keys: "tab", Help: "the other pane, or ⇧tab", Bar: "pane"},
	{Group: "panes", Keys: "h l", Help: "log: all stations / this one", Bar: "log"},
	{Group: "panes", Keys: "z", Help: "zoom the pane / show both", Bar: "zoom"},
	{Group: "panes", Keys: "+ -", Help: "grow / shrink the pane"},
	{Group: "panes", Keys: "=", Help: "reset the split"},
}

func bindingsFor(p pane) []draw.Binding {
	return append(shownBindings(p), globalBindings...)
}

func shownBindings(p pane) []draw.Binding {
	if p == fleetPane {
		return append(slices.Clone(paneBindings[p]), actions.Shortcuts...)
	}
	return paneBindings[p]
}
