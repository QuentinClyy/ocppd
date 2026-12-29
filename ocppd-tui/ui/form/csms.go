package form

import (
	"errors"
	"strings"

	"charm.land/huh/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

type address struct{ Ws, Wss string }

func (a *address) ws() string  { return strings.TrimSpace(a.Ws) }
func (a *address) wss() string { return strings.TrimSpace(a.Wss) }

func (a *address) secure() string {
	if a.wss() != "" || a.ws() == "" {
		return a.wss()
	}
	return "wss://" + strings.TrimPrefix(a.ws(), "ws://")
}

func (a *address) plain() string {
	return or(a.ws(), a.wss())
}

func (a *address) isEmpty() bool {
	return a.ws() == "" && a.wss() == ""
}

func checkWs(text string) error {
	if text = strings.TrimSpace(text); text != "" && !strings.HasPrefix(text, "ws://") {
		return errors.New("ws must start with ws://")
	}
	return nil
}

func checkWss(text string) error {
	if text = strings.TrimSpace(text); text != "" && !strings.HasPrefix(text, "wss://") {
		return errors.New("wss must start with wss://")
	}
	return nil
}

func Csms(ws, wss string) *Form {
	a := &address{Ws: ws, Wss: wss}
	page := newStep("",
		input("ws", "", &a.Ws).validated(checkWs),
		input("wss", "", &a.Wss).derived(a.sameOverWss, a).validated(func(text string) error {
			if a.ws() == "" && strings.TrimSpace(text) == "" {
				return errors.New("needs a ws:// or a wss:// url")
			}
			return checkWss(text)
		}),
		huh.NewNote().DescriptionFunc(a.preview, a),
	)
	page.group.Title("What is the address of the CSMS?").
		Description("{ocpp} becomes the station's version, and its id is added at the end\n")
	f := &Form{
		title:   "csms",
		subject: "where new stations connect",
		steps:   []step{page},
		enter:   "save",
		skip:    "save",
		line:    func() string { return command.SetDefaultCsms(a.ws(), a.wss()) },
	}
	return f.build(keyMap())
}

func (a *address) sameOverWss() string {
	if a.ws() == "" {
		return "the same address over wss://"
	}
	return a.secure()
}

func (a *address) preview() string {
	row := func(profiles, ocpp, url string) string {
		if url == "" {
			return draw.Dim.Render(draw.Pad(profiles, labelWidth)+draw.Pad(ocpp, 8)) + draw.Dim.Render("—")
		}
		return draw.Dim.Render(draw.Pad(profiles, labelWidth)+draw.Pad(ocpp, 8)) +
			strings.ReplaceAll(strings.TrimSuffix(url, "/"), "{ocpp}", ocpp) + "/CP1"
	}
	valid := checkWs(a.Ws) == nil && checkWss(a.Wss) == nil
	low, high := a.plain(), a.secure()
	if !valid {
		low, high = "", ""
	}
	return strings.Join([]string{
		"",
		draw.Dim.Render(draw.Pad("PROFILE", labelWidth) + draw.Pad("OCPP", 8) + "CONNECTS TO"),
		row("0, 1", "1.6", low), row("", "2.0.1", low), row("2, 3", "1.6", high), row("", "2.0.1", high),
		"",
		draw.Dim.Render("stations already running keep their address"),
	}, "\n")
}
