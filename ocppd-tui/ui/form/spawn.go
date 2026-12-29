package form

import (
	"charm.land/huh/v2"
)

type spawn struct {
	IsNumbered bool
	Prefix     string
	Count      string
	Password   string
	Stations   []listed

	IsV16      bool
	Vendor     string
	Model      string
	Connectors string
	IsFixed    bool

	IsAC bool
	AC   supply
	DC   supply

	Csms     address
	daemon   address
	IsOnline bool

	IsWanted bool
}

type supply struct{ Volts, Phases, Amps, Output string }

func Spawn(ws, wss string) *Form {
	s := &spawn{daemon: address{Ws: ws, Wss: wss}, IsNumbered: true, IsV16: true, IsAC: true, IsFixed: true, IsOnline: true, IsWanted: true, DC: supply{Phases: "3"}}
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
	page := newStep("stations", newStationList(&s.Stations))
	page.group.Title("Which stations?").
		Description("an id, or an id and its password separated by a space: CP1 secret\nenter on an empty line goes on\n").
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
		choice("cable", "fixed", "socket", &s.IsFixed),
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
		input("ws", "", &s.Csms.Ws).derived(s.wsHint, s).validated(checkWs),
		input("wss", "", &s.Csms.Wss).derived(s.wssHint, s).validated(checkWss),
		choice("connect", "at once", "stay offline", &s.IsOnline),
	)
	page.group.Title("Where do they connect?").Description("an empty field keeps what is shown in grey\n")
	return page
}

func (s *spawn) wsHint() string {
	if !s.Csms.isEmpty() {
		return ""
	}
	return s.daemon.ws()
}

func (s *spawn) wssHint() string {
	if s.Csms.isEmpty() {
		return s.daemon.secure()
	}
	return s.Csms.secure()
}

func (s *spawn) confirm() step {
	return newStep("confirm",
		choice("", "spawn", "cancel", &s.IsWanted).Inline(false).
			TitleFunc(s.question, s).DescriptionFunc(s.summary, s))
}
