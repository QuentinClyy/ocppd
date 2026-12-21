package form

import (
	"errors"
	"strings"

	"charm.land/huh/v2"
)

type spawn struct {
	IsNumbered bool
	Prefix     string
	Count      string
	Password   string
	Stations   string

	IsV16      bool
	Vendor     string
	Model      string
	Connectors string

	IsAC bool
	AC   supply
	DC   supply

	Csms     string
	IsOnline bool

	IsWanted bool
}

type supply struct{ Volts, Phases, Amps, Output string }

func Spawn() *Form {
	s := &spawn{IsNumbered: true, IsV16: true, IsAC: true, IsOnline: true, IsWanted: true, DC: supply{Phases: "3"}}
	f := &Form{
		title: "spawn",
		steps: []step{s.naming(), s.numbered(), s.listing(), s.model(), s.ac(), s.dc(), s.connection(), s.confirm()},
		enter: "confirm",
		skip:  "skip",
		line: func() string {
			if !s.IsWanted {
				return ""
			}
			return s.line()
		},
	}
	return f.build(keyMap())
}

func (s *spawn) naming() step {
	page := newStep("stations", choice("ids", "prefix and count", "a list", &s.IsNumbered))
	page.group.Title("How do you want to name the stations?\n")
	return page
}

func (s *spawn) numbered() step {
	page := newStep("stations",
		input("prefix", "CP", &s.Prefix),
		whole("count", "1", &s.Count),
		input("password", "none, shared by all of them", &s.Password),
	)
	page.group.Title("Which stations?").Description(defaultsHint).
		WithHideFunc(func() bool { return !s.IsNumbered })
	return page
}

func (s *spawn) listing() step {
	page := newStep("stations", huh.NewText().
		Title("stations").Description("one per line, an id and an optional password").
		Value(&s.Stations).Lines(8).ExternalEditor(false).
		Validate(func(text string) error {
			if strings.TrimSpace(text) == "" {
				return errors.New("add at least one station id")
			}
			return nil
		}))
	page.group.Title("Which stations?\n").
		WithHideFunc(func() bool { return s.IsNumbered })
	return page
}

func (s *spawn) model() step {
	page := newStep("model",
		choice("ocpp", "1.6", "2.0.1", &s.IsV16),
		input("vendor", "ocppd", &s.Vendor),
		input("model", "sim", &s.Model),
		whole("connectors", "1", &s.Connectors),
		choice("current", "ac", "dc", &s.IsAC),
	)
	page.group.Title("What kind of station?").Description(defaultsHint)
	return page
}

func (s *spawn) ac() step {
	page := newStep("electrical",
		number("voltage V", "230", &s.AC.Volts),
		whole("phases", "1", &s.AC.Phases),
		number("max A", "32", &s.AC.Amps),
		huh.NewNote().DescriptionFunc(s.rating, s),
	)
	page.group.Title("What does each connector supply?").Description(defaultsHint).
		WithHideFunc(func() bool { return !s.IsAC })
	return page
}

func (s *spawn) dc() step {
	page := newStep("electrical",
		number("voltage V", "230", &s.DC.Volts),
		number("max A", "32", &s.DC.Amps),
		number("dc out A", "500", &s.DC.Output),
		huh.NewNote().DescriptionFunc(s.rating, s),
	)
	page.group.Title("What does each connector supply?").Description(defaultsHint).
		WithHideFunc(func() bool { return s.IsAC })
	return page
}

func (s *spawn) connection() step {
	page := newStep("connection",
		input("csms", "the daemon's own (--csms)", &s.Csms),
		choice("connect", "at once", "stay offline", &s.IsOnline),
	)
	page.group.Title("Where do they connect?").Description(defaultsHint)
	return page
}

func (s *spawn) confirm() step {
	return newStep("confirm",
		choice("", "spawn", "cancel", &s.IsWanted).Inline(false).
			TitleFunc(s.question, s).DescriptionFunc(s.summary, s))
}
