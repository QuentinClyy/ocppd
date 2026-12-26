package ui

import (
	"strings"
	"testing"

	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/logpane"
)

func wireLine(station, direction, frame string) string {
	return `{"kind":"wire","station":"` + station + `","at":0,"direction":"` + direction + `","frame":` + quoted(frame) + `}`
}

func quoted(frame string) string {
	return `"` + strings.ReplaceAll(frame, `"`, `\"`) + `"`
}

func logged(m Model, lines ...string) Model {
	for _, line := range lines {
		m = m.addLog(logpane.Parse(line, m.zone))
	}
	return m
}

func kinds(m Model) []string {
	var shown []string
	for _, e := range m.log.Shown(m.logFilter()) {
		shown = append(shown, e.Kind)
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

	last := m.log.Shown(m.logFilter())[1]
	if last.Kind != "→ Reset error" || !last.IsAlarm {
		t.Fatalf("got %q alarm=%v", last.Kind, last.IsAlarm)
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

func Test_given_a_result_without_a_logged_call_when_logged_then_it_shows_as_a_result_with_its_payload(t *testing.T) {
	m, _ := recording()

	m = logged(m, wireLine("CP1", "in", `[3,"9",{}]`))

	e := m.log.Shown(m.logFilter())[0]
	if e.Kind != "← result" || e.Text != `{}` {
		t.Fatalf("got %q %q", e.Kind, e.Text)
	}
}

func Test_given_a_call_frame_when_logged_then_the_row_shows_only_its_payload(t *testing.T) {
	m, _ := recording()

	m = logged(m, wireLine("CP1", "out", `[2,"7","Authorize",{"idTag":"A"}]`))

	if got := m.log.Shown(m.logFilter())[0].Text; got != `{"idTag":"A"}` {
		t.Fatalf("got %s", got)
	}
}

func Test_given_a_call_error_when_logged_then_the_row_shows_its_code_and_description(t *testing.T) {
	m, _ := recording()

	m = logged(m, wireLine("CP1", "out", `[4,"c1","NotSupported","no reset",{}]`))

	if got := m.log.Shown(m.logFilter())[0].Text; got != `"NotSupported" "no reset"` {
		t.Fatalf("got %s", got)
	}
}

func Test_given_a_pretty_printed_frame_when_logged_then_the_row_stays_on_one_line(t *testing.T) {
	m, _ := recording()

	m = logged(m, wireLine("CP1", "in", `[3,"9",{\n"status": "Accepted"\n}]`))

	if got := m.log.Shown(m.logFilter())[0].Text; got != `{"status":"Accepted"}` {
		t.Fatalf("got %q", got)
	}
}

func Test_given_a_frame_row_when_copied_then_the_whole_frame_is_copied(t *testing.T) {
	m, _ := recording()
	m = logged(m, wireLine("CP1", "out", `[2,"7","Authorize",{"idTag":"A"}]`))

	_, lines := m.log.Key("y", m.logFilter(), 10)

	if len(lines) != 1 || !strings.HasSuffix(lines[0], `[2,"7","Authorize",{"idTag":"A"}]`) {
		t.Fatalf("got %v", lines)
	}
}

func Test_given_a_frame_row_when_enter_is_pressed_then_the_frame_is_shown_indented_until_esc(t *testing.T) {
	m, _ := recording()
	m.width, m.height = 80, 24
	m = logged(m, wireLine("CP1", "out", `[2,"7","Authorize",{"idTag":"A"}]`))

	m = press(m, "tab", "enter")
	opened := strings.Join(m.readingLines(), "\n")
	m = press(m, "esc")

	if !strings.Contains(opened, "\n    \"idTag\": \"A\"") || m.reading != nil {
		t.Fatalf("got %q open=%v", opened, m.reading != nil)
	}
}

func Test_given_a_long_opened_line_when_the_wheel_turns_then_it_scrolls_and_stops_at_the_top(t *testing.T) {
	m, _ := recording()
	m.width, m.height = 80, 10
	m = logged(m, wireLine("CP1", "out", `[2,"7","DataTransfer",{"a":1,"b":2,"c":3,"d":4,"e":5,"f":6}]`))
	m = press(m, "tab", "enter")

	down, _ := m.Update(tea.MouseWheelMsg{Button: tea.MouseWheelDown})
	up, _ := down.(Model).Update(tea.MouseWheelMsg{Button: tea.MouseWheelUp})
	top, _ := up.(Model).Update(tea.MouseWheelMsg{Button: tea.MouseWheelUp})

	if got := down.(Model).readingTop; got != wheelStep || top.(Model).readingTop != 0 {
		t.Fatalf("got %d then %d", got, top.(Model).readingTop)
	}
}
