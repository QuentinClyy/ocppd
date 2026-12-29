package actions

import (
	"slices"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

var Shortcuts = []draw.Binding{
	{Group: "actions", Keys: "f", Help: "fault the connector"},
	{Group: "actions", Keys: "c", Help: "clear its fault and repair its lock"},
	{Group: "actions", Keys: "U", Help: "unplug from the car only"},
	{Group: "actions", Keys: "e", Help: "EV stops drawing power"},
	{Group: "actions", Keys: "r", Help: "EV resumes drawing power"},
	{Group: "actions", Keys: "o", Help: "take offline / bring online"},
	{Group: "actions", Keys: "b", Help: "backup power, 1.6"},
	{Group: "actions", Keys: "t", Help: "fail the next transfer"},
	{Group: "actions", Keys: "F", Help: "fault the station, 1.6"},
	{Group: "actions", Keys: "C", Help: "clear the station fault, 1.6"},
}

func IsShortcut(key string) bool {
	return slices.ContainsFunc(Shortcuts, func(b draw.Binding) bool { return b.Keys == key })
}
