package ui

import (
	"strings"
	"testing"
)

func wireLine(station, direction, frame string) string {
	return `{"kind":"wire","station":"` + station + `","at":0,"direction":"` + direction + `","frame":` + quoted(frame) + `}`
}

func quoted(frame string) string {
	return `"` + strings.ReplaceAll(frame, `"`, `\"`) + `"`
}

func logged(m Model, lines ...string) Model {
	for _, line := range lines {
		m = m.addLog(m.named(logEntry(line, m.zone)))
	}
	return m
}

func kinds(m Model) []string {
	var shown []string
	for _, e := range m.shownLog() {
		shown = append(shown, e.kind)
	}
	return shown
}

func Test_given_the_log_pane_when_w_is_pressed_then_wire_log_is_turned_on(t *testing.T) {
	m, sent := recording()

	press(m, "tab", "w")

	if got := strings.Join(*sent, ","); got != `{"command":"wire_log","on":true}` {
		t.Fatalf("got %s", got)
	}
}

func Test_given_wire_log_on_when_w_is_pressed_then_it_is_turned_off(t *testing.T) {
	m, sent := recording()
	m = press(m, "tab", "w")
	*sent = nil

	press(m, "w")

	if got := strings.Join(*sent, ","); got != `{"command":"wire_log","on":false}` {
		t.Fatalf("got %s", got)
	}
}

func Test_given_a_call_and_its_result_when_logged_then_the_result_carries_the_call_action(t *testing.T) {
	m, _ := recording()

	m = logged(m,
		wireLine("CP1", "out", `[2,"7","Authorize",{"idTag":"A"}]`),
		wireLine("CP1", "in", `[3,"7",{"idTagInfo":{"status":"Accepted"}}]`),
	)

	if got := strings.Join(kinds(m), ","); got != "→ Authorize,← Authorize" {
		t.Fatalf("got %s", got)
	}
}

func Test_given_a_csms_call_answered_with_an_error_when_logged_then_the_error_is_an_alarm_named_after_the_call(t *testing.T) {
	m, _ := recording()

	m = logged(m,
		wireLine("CP1", "in", `[2,"c1","Reset",{"type":"Soft"}]`),
		wireLine("CP1", "out", `[4,"c1","NotSupported","",{}]`),
	)

	last := m.shownLog()[1]
	if last.kind != "→ Reset error" || !last.isAlarm {
		t.Fatalf("got %q alarm=%v", last.kind, last.isAlarm)
	}
}

func heartbeatsAndStatus() Model {
	m, _ := recording()
	return logged(m,
		wireLine("CP1", "out", `[2,"1","Heartbeat",{}]`),
		wireLine("CP1", "in", `[3,"1",{"currentTime":"2026-12-23T00:00:00Z"}]`),
		wireLine("CP1", "out", `[2,"2","StatusNotification",{}]`),
	)
}

func Test_given_a_heartbeat_its_result_and_a_status_frame_when_logged_then_only_the_status_frame_shows(t *testing.T) {
	m := heartbeatsAndStatus()

	shown := kinds(m)

	if strings.Join(shown, ",") != "→ StatusNotification" {
		t.Fatalf("got %v", shown)
	}
}

func Test_given_hidden_heartbeats_when_H_is_pressed_then_the_heartbeat_and_its_result_show(t *testing.T) {
	m := heartbeatsAndStatus()

	m = press(m, "tab", "H")

	if got := strings.Join(kinds(m), ","); got != "→ Heartbeat,← Heartbeat,→ StatusNotification" {
		t.Fatalf("got %s", got)
	}
}

func Test_given_a_result_without_a_logged_call_when_logged_then_it_shows_as_a_result_with_the_raw_frame(t *testing.T) {
	m, _ := recording()

	m = logged(m, wireLine("CP1", "in", `[3,"9",{}]`))

	e := m.shownLog()[0]
	if e.kind != "← result" || e.text != `[3,"9",{}]` {
		t.Fatalf("got %q %q", e.kind, e.text)
	}
}
