package logpane

import (
	"testing"
	"time"
)

func Test_given_an_event_line_when_logged_then_time_station_kind_and_sorted_fields(t *testing.T) {
	raw := `{"station":"CP1","at":1792893141250,"kind":"status_changed","status":"Charging","connector":1}`

	line := Parse(raw, time.UTC).String()

	want := "01:52:21  CP1        status_changed         connector=1 status=Charging"
	if line != want {
		t.Fatalf("got  %q\nwant %q", line, want)
	}
}

func Test_given_events_when_logged_then_only_faults_and_refusals_are_alarms(t *testing.T) {
	for raw, want := range map[string]bool{
		`{"kind":"status_changed","status":"Faulted"}`:  true,
		`{"kind":"connect_failed"}`:                     true,
		`{"kind":"intent_rejected"}`:                    true,
		`{"kind":"status_changed","status":"Charging"}`: false,
	} {
		if got := Parse(raw, time.UTC).IsAlarm; got != want {
			t.Fatalf("%s: got %v", raw, got)
		}
	}
}

func Test_given_a_nested_field_when_logged_then_it_shows_as_json(t *testing.T) {
	raw := `{"station":"CP1","at":0,"kind":"intent_rejected","intent":{"command":"stop"}}`

	line := Parse(raw, time.UTC).String()

	want := `00:00:00  CP1        intent_rejected        intent={"command":"stop"}`
	if line != want {
		t.Fatalf("got  %q\nwant %q", line, want)
	}
}

func Test_given_a_line_that_is_not_json_when_logged_then_kept_as_is(t *testing.T) {
	raw := "not json"

	line := Parse(raw, time.UTC).String()

	if line != raw {
		t.Fatalf("got %q", line)
	}
}
