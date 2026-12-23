package filter

import (
	"strings"

	"charm.land/bubbles/v2/textinput"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

func New() textinput.Model {
	input := draw.NewInput("")
	input.Prompt = " "
	return input
}

func Matches(text, filter string) bool {
	filter = strings.TrimSpace(filter)
	return filter == "" || strings.Contains(strings.ToLower(text), strings.ToLower(filter))
}
