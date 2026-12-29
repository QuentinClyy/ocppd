package form

import (
	"strings"
	"testing"
)

func Test_given_only_ws_when_saved_then_both_are_sent_and_wss_is_the_same_address(t *testing.T) {
	f := opened(Csms("", ""))

	typeIn(f, "ws://localhost:8180/ocpp/{ocpp}")
	text := shown(f)
	typeIn(f, "enter", "enter")

	for _, want := range []string{"ws://localhost:8180/ocpp/1.6/CP1", "ws://localhost:8180/ocpp/2.0.1/CP1", "wss://localhost:8180/ocpp/2.0.1/CP1", "stations already running keep their address"} {
		if !strings.Contains(text, want) {
			t.Fatalf("no %q in\n%s", want, text)
		}
	}
	sent(t, f, `{"command":"set_default_csms","url":{"ws":"ws://localhost:8180/ocpp/{ocpp}","wss":""}}`)
}

func Test_given_the_daemon_has_both_when_opened_then_they_are_there_to_edit(t *testing.T) {
	f := opened(Csms("ws://a", "wss://b"))

	typeIn(f, "ctrl+s")

	sent(t, f, `{"command":"set_default_csms","url":{"ws":"ws://a","wss":"wss://b"}}`)
}

func Test_given_a_wrong_scheme_or_nothing_when_saved_then_the_form_says_why_and_stays(t *testing.T) {
	cases := map[string][]string{
		"ws must start with ws://":      {"http://a", "enter"},
		"wss must start with wss://":    {"enter", "ws://b", "enter"},
		"needs a ws:// or a wss:// url": {"enter", "enter"},
	}
	for reason, keys := range cases {
		f := opened(Csms("", ""))

		typeIn(f, keys...)

		if text := shown(f); !strings.Contains(text, reason) || f.Closed() {
			t.Fatalf("%v: no %q in\n%s", keys, reason, text)
		}
	}
}

func Test_given_a_ws_and_a_wss_typed_when_spawned_then_both_are_in_the_line(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "ctrl+s", "shift+tab", "ws://a", "enter", "wss://b", "enter", "enter", "enter")

	sent(t, f, `{"command":"spawn","count":1,"csms":{"ws":"ws://a","wss":"wss://b"},"ocpp":"1.6","prefix":"CP"}`)
}

func Test_given_nothing_typed_when_on_the_connection_step_then_the_daemon_addresses_are_in_grey(t *testing.T) {
	f := opened(Spawn("ws://daemon/{ocpp}", ""))

	typeIn(f, "ctrl+s", "shift+tab", "tab")

	if text := shown(f); !strings.Contains(text, "ws://daemon/{ocpp}") || !strings.Contains(text, "wss://daemon/{ocpp}") {
		t.Fatalf("got\n%s", text)
	}
}
