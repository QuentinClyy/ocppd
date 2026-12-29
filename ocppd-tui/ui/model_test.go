package ui

import (
	"strings"
	"testing"

	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ocppd"
	"github.com/charmbracelet/x/ansi"
)

func charging() Model {
	m := New(func(string) error { return nil })
	for _, line := range []string{
		`{"station":"CP1","at":1,"kind":"connected"}`,
		`{"station":"CP1","at":2,"kind":"boot_status","status":"Accepted"}`,
		`{"station":"CP1","at":3,"kind":"status_changed","connector":1,"status":"Charging"}`,
		`{"station":"CP1","at":3,"kind":"status_changed","connector":2,"status":"Available"}`,
		`{"station":"CP1","at":4,"kind":"transaction_started","connector":1,"transaction_id":1042}`,
		`{"station":"CP1","at":5,"kind":"meter_sample","connector":1,"register_wh":9.0,"power_w":11000.0,"soc":0.47}`,
	} {
		next, _ := m.Update(ocppd.EventsMsg{line})
		m = next.(Model)
	}
	return expandAll(m)
}

func screen(m Model, width, height int) []string {
	m.width, m.height = width, height
	return strings.Split(ansi.Strip(render(m)), "\n")
}

func drawn(t *testing.T, lines, want []string) {
	t.Helper()
	for index, line := range want {
		if strings.TrimRight(lines[index], " ") != line {
			t.Fatalf("line %d\ngot  %q\nwant %q", index, lines[index], line)
		}
	}
}

func Test_given_a_charging_station_when_rendered_then_totals_and_a_row_for_it_and_each_connector(t *testing.T) {
	m := charging()
	m.csms = "ws://csms/ocpp"

	drawn(t, screen(m, 100, 24), []string{
		"  ocppd   ws://csms/ocpp",
		"",
		"  1 station · 1 charging · 11.0 kW",
		"",
		"  STATION       OCPP    LINK   BOOT       STATUS           kW  SOC               TX",
		"  ▾ CP1         1.6     up     Accepted   1 charging     11.0",
		"      1                                   Charging       11.0  ━━━━━━━━━━  47%   1042",
		"      2                                   Available         —  —                 —",
		"",
		"   all stations   CP1",
		"",
	})
}

func Test_given_80_columns_when_rendered_then_the_gauge_goes_and_the_transaction_stays(t *testing.T) {
	line := strings.TrimRight(screen(charging(), 80, 24)[6], " ")

	if line != "      1                                   Charging       11.0  47%     1042" {
		t.Fatalf("got %q", line)
	}
}

func Test_given_stations_in_trouble_when_rendered_then_the_totals_count_them(t *testing.T) {
	m := New(func(string) error { return nil })
	m.fleet = fleetOf(
		`{"station":"CP1","at":1,"kind":"status_changed","connector":1,"status":"Faulted"}`,
		`{"station":"CP2","at":1,"kind":"connect_failed"}`,
		`{"station":"CP3","at":1,"kind":"offline"}`,
	)

	if line := screen(m, 100, 24)[2]; strings.TrimSpace(line) != "3 stations · 1 faulted · 1 down · 1 off" {
		t.Fatalf("got %q", line)
	}
}

func Test_given_an_id_wider_than_its_column_when_rendered_then_it_is_cut_and_the_columns_stay_aligned(t *testing.T) {
	m := New(func(string) error { return nil })
	m.fleet = fleetOf(`{"station":"CP1-with-a-very-long-station-id","at":1,"kind":"status_changed","connector":1,"status":"Available"}`)

	lines := screen(m, 100, 24)

	if header, row := strings.Index(lines[4], "OCPP"), []rune(lines[5]); string(row[header:header+3]) != "1.6" {
		t.Fatalf("got\n%s\n%s", lines[4], lines[5])
	}
}

func Test_given_any_size_when_rendered_then_the_screen_is_exactly_the_terminal_height(t *testing.T) {
	m := charging()

	for _, size := range [][2]int{{80, 24}, {100, 40}, {160, 30}} {
		lines := screen(m, size[0], size[1])

		if len(lines) != size[1] {
			t.Fatalf("%v: got %d lines", size, len(lines))
		}
	}
}

func Test_given_a_wide_terminal_when_rendered_then_the_log_sits_beside_the_fleet(t *testing.T) {
	m := charging()

	lines := screen(m, 160, 30)

	if !strings.Contains(lines[4], "STATION") || !strings.Contains(lines[4], "│  all stations ") {
		t.Fatalf("got %q", lines[4])
	}
}

func Test_given_a_line_wider_than_the_terminal_when_rendered_then_it_is_cut_to_the_width(t *testing.T) {
	m := charging()

	for _, line := range screen(m, 40, 24) {
		if ansi.StringWidth(line) > 40 {
			t.Fatalf("got %d columns: %q", ansi.StringWidth(line), line)
		}
	}
}

func Test_given_q_when_pressed_then_the_program_quits(t *testing.T) {
	m := New(func(string) error { return nil })

	_, cmd := m.Update(tea.KeyPressMsg{Code: 'q', Text: "q"})

	if cmd == nil {
		t.Fatal("no command")
	}
	if _, quit := cmd().(tea.QuitMsg); !quit {
		t.Fatalf("got %T", cmd())
	}
}

func greeted(expected, daemon string) Model {
	m := charging().Expecting(expected)
	next, _ := m.Update(ocppd.EventsMsg{`{"kind":"daemon","csms":"ws://x","version":"` + daemon + `"}`})
	return next.(Model)
}

func Test_given_an_older_daemon_when_rendered_then_the_header_warns_and_says_how_to_restart(t *testing.T) {
	m := greeted("0.3.0", "0.2.0")

	header := screen(m, 100, 24)[0]

	if !strings.Contains(header, "daemon 0.2.0 ≠ 0.3.0 · Q restarts") {
		t.Fatalf("got %q", header)
	}
}

func Test_given_a_daemon_of_the_same_version_when_rendered_then_no_warning(t *testing.T) {
	m := greeted("0.3.0", "0.3.0")

	header := screen(m, 100, 24)[0]

	if strings.Contains(header, "≠") {
		t.Fatalf("got %q", header)
	}
}

func Test_given_a_tui_started_without_an_expected_version_when_rendered_then_no_warning(t *testing.T) {
	m := greeted("", "0.2.0")

	header := screen(m, 100, 24)[0]

	if strings.Contains(header, "≠") {
		t.Fatalf("got %q", header)
	}
}

func Test_given_a_shutdown_asked_for_when_the_connection_closes_then_it_quits_without_reporting_a_loss(t *testing.T) {
	m, _ := recording()
	m = press(m, "Q", "y")

	next, cmd := m.Update(ocppd.ClosedMsg{})

	if next.(Model).Lost() || cmd == nil {
		t.Fatalf("lost %v, cmd %v", next.(Model).Lost(), cmd)
	}
}

func Test_given_no_shutdown_when_the_connection_closes_then_it_quits_and_reports_the_loss(t *testing.T) {
	m, _ := recording()

	next, cmd := m.Update(ocppd.ClosedMsg{})

	if !next.(Model).Lost() || cmd == nil {
		t.Fatalf("lost %v, cmd %v", next.(Model).Lost(), cmd)
	}
}

func Test_given_the_daemon_line_when_received_then_the_header_shows_its_url_and_the_log_skips_it(t *testing.T) {
	m, _ := recording()

	next, _ := m.Update(ocppd.EventsMsg{`{"kind":"daemon","csms":"ws://steve/ocpp","version":"0.2.0"}`})

	m = next.(Model)
	if m.csms != "ws://steve/ocpp" || len(m.log.Lines()) != 0 {
		t.Fatalf("csms %q, log %v", m.csms, m.log)
	}
}

func Test_given_a_daemon_without_a_csms_when_it_greets_then_the_csms_screen_opens(t *testing.T) {
	m, _ := recording()
	m = sized(m, 100, 30)

	next, _ := m.Update(ocppd.EventsMsg{`{"kind":"daemon","csms":"","wss":"","version":"0.2.0"}`})

	if text := strings.Join(screen(next.(Model), 100, 30), "\n"); !strings.Contains(text, "What is the address of the CSMS?") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_a_csms_saved_when_the_daemon_greets_again_then_the_header_shows_both_and_the_bar_says_so(t *testing.T) {
	m, _ := recording()
	next, _ := m.Update(ocppd.EventsMsg{`{"kind":"daemon","csms":"ws://a","wss":"","version":"0.2.0"}`})

	next, _ = next.(Model).Update(ocppd.EventsMsg{`{"kind":"daemon","csms":"ws://a","wss":"wss://b","version":"0.2.0"}`})

	m = next.(Model)
	if header := screen(m, 100, 24)[0]; !strings.Contains(header, "ws://a · wss://b") || !strings.Contains(m.bar(), "csms saved") {
		t.Fatalf("header %q, bar %q", header, m.bar())
	}
}

func Test_given_the_fleet_when_S_then_the_csms_screen_opens_with_the_daemon_address(t *testing.T) {
	m, _ := recording()
	next, _ := sized(m, 100, 30).Update(ocppd.EventsMsg{`{"kind":"daemon","csms":"ws://a","wss":"","version":"0.2.0"}`})

	m = press(next.(Model), "S")

	if text := strings.Join(screen(m, 100, 30), "\n"); !strings.Contains(text, "wss://a/CP1") {
		t.Fatalf("got\n%s", text)
	}
}

func applied(lines ...string) Model {
	m := New(func(string) error { return nil })
	for _, line := range lines {
		next, _ := m.Update(ocppd.EventsMsg{line})
		m = next.(Model)
	}
	return expandAll(m)
}

func Test_given_a_2_0_1_connector_charging_without_a_sample_when_rendered_then_counted_without_kw(t *testing.T) {
	m := applied(`{"station":"CS1","at":1,"kind":"transaction_event","evse":1,"transaction_id":"t1","event_type":"Started","charging_state":"Charging"}`)

	text := strings.Join(screen(m, 100, 24), "\n")

	if !strings.Contains(text, "1 station · 1 charging") || strings.Contains(text, "kW ·") || strings.Contains(text, "0.0 kW") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_a_1_6_transaction_with_charging_status_when_no_sample_yet_then_counted(t *testing.T) {
	m := applied(
		`{"station":"CP1","at":1,"kind":"status_changed","connector":1,"status":"Charging"}`,
		`{"station":"CP1","at":2,"kind":"transaction_started","connector":1,"transaction_id":7}`,
	)

	if text := strings.Join(screen(m, 100, 24), "\n"); !strings.Contains(text, "1 station · 1 charging") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_a_stopped_transaction_when_the_status_still_says_charging_then_not_counted(t *testing.T) {
	m := applied(
		`{"station":"CP1","at":1,"kind":"status_changed","connector":1,"status":"Charging"}`,
		`{"station":"CP1","at":2,"kind":"transaction_started","connector":1,"transaction_id":7}`,
		`{"station":"CP1","at":3,"kind":"transaction_stopped","connector":1,"transaction_id":7}`,
	)

	if text := strings.Join(screen(m, 100, 24), "\n"); strings.Contains(text, "charging") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_a_suspended_2_0_1_connector_when_its_last_sample_had_power_then_not_counted(t *testing.T) {
	m := applied(
		`{"station":"CS1","at":1,"kind":"transaction_event","evse":1,"transaction_id":"t1","event_type":"Started","charging_state":"Charging"}`,
		`{"station":"CS1","at":2,"kind":"meter_sample","evse":1,"register_wh":9.0,"power_w":11000.0,"soc":0.47}`,
		`{"station":"CS1","at":3,"kind":"transaction_event","evse":1,"transaction_id":"t1","event_type":"Updated","charging_state":"SuspendedEV"}`,
	)

	if text := strings.Join(screen(m, 100, 24), "\n"); strings.Contains(text, "1 charging") {
		t.Fatalf("got\n%s", text)
	}
}
