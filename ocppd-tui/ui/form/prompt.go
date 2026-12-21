package form

import (
	"fmt"
	"strings"

	"charm.land/huh/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

func IDTag(at command.Target) *Form {
	var tag string
	page := newStep("", huh.NewInput().Value(&tag))
	page.group.Title("id tag" + draw.Dim.Render(fmt.Sprintf("  %s · connector %d", at.Station, at.Connector)))
	f := &Form{
		steps: []step{page},
		enter: "present",
		line: func() string {
			if strings.TrimSpace(tag) == "" {
				return ""
			}
			return command.Authorize(at, strings.TrimSpace(tag))
		},
	}
	return f.build(keyMap())
}

func Confirm(question, detail, line string) *Form {
	var isYes bool
	page := newStep("", choice("", "yes", "no", &isYes).Title(""))
	page.group.Title(question + draw.Dim.Render("  "+detail))
	f := &Form{
		steps: []step{page},
		enter: "confirm",
		line: func() string {
			if !isYes {
				return ""
			}
			return line
		},
	}
	keys := keyMap()
	keys.Confirm.Accept.SetEnabled(true)
	keys.Confirm.Reject.SetEnabled(true)
	return f.build(keys)
}
