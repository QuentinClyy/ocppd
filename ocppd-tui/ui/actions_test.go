package ui

import (
	"errors"
	"strings"
	"testing"
)

func Test_given_a_selected_connector_when_x_and_a_letter_then_its_command_is_sent_and_the_bar_says_so(t *testing.T) {
	want := map[string]string{
		"f": `{"command":"fault","connector":2,"station":"CP1"}`,
		"c": `{"command":"clear_fault","connector":2,"station":"CP1"}`,
		"l": `{"command":"lock_failure","connector":2,"station":"CP1"}`,
		"U": `{"command":"unplug_ev","connector":2,"station":"CP1"}`,
		"e": `{"command":"suspend_ev","connector":2,"station":"CP1"}`,
		"r": `{"command":"resume_ev","connector":2,"station":"CP1"}`,
		"o": `{"command":"disconnect","station":"CP1"}`,
		"x": `{"command":"power_cut","station":"CP1"}`,
		"F": `{"command":"fault","connector":0,"station":"CP1"}`,
		"C": `{"command":"clear_fault","connector":0,"station":"CP1"}`,
	}

	for key, line := range want {
		m, sent := recording()

		m = press(m, "j", "j", "x", key)

		if len(*sent) != 1 || (*sent)[0] != line || m.actions != nil || !strings.Contains(m.bar(), "sent to CP1") {
			t.Fatalf("%s: sent %v, bar %q", key, *sent, m.bar())
		}
	}
}

func Test_given_the_actions_when_moved_to_one_and_entered_then_it_is_sent(t *testing.T) {
	m, sent := recording()

	press(m, "j", "x", "j", "j", "enter")

	if len(*sent) != 1 || (*sent)[0] != `{"command":"lock_failure","connector":1,"station":"CP1"}` {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_a_station_held_offline_when_x_then_o_then_it_is_connected(t *testing.T) {
	m, sent := recording()
	m = receive(m, `{"station":"CP1","at":1,"kind":"offline"}`)

	press(m, "x", "o")

	if len(*sent) != 1 || (*sent)[0] != `{"command":"connect","station":"CP1"}` {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_a_station_with_two_connectors_when_x_then_f_then_the_action_says_to_pick_one_and_nothing_is_sent(t *testing.T) {
	m, sent := recording()

	m = press(sized(m, 100, 40), "x", "f")

	if text := strings.Join(screen(m, 100, 40), "\n"); len(*sent) != 0 || !strings.Contains(text, "open the station and pick a connector") {
		t.Fatalf("sent %v in\n%s", *sent, text)
	}
}

func Test_given_a_2_0_1_station_when_a_1_6_action_is_pressed_then_nothing_is_sent(t *testing.T) {
	for _, key := range []string{"b", "F", "C"} {
		m, sent := recording()
		m.fleet = fleetOf(`{"station":"CP1","at":1,"kind":"status_changed","evse":1,"connector":1,"status":"Available"}`)

		m = press(m, "x", key)

		if len(*sent) != 0 || m.form != nil || m.actions == nil {
			t.Fatalf("%s: sent %v", key, *sent)
		}
	}
}

func Test_given_the_backup_power_question_when_answered_then_the_answer_is_sent(t *testing.T) {
	for key, line := range map[string]string{
		"n":     `{"backup":false,"command":"backup_power","station":"CP1"}`,
		"enter": `{"backup":true,"command":"backup_power","station":"CP1"}`,
	} {
		m, sent := recording()

		m = press(m, "x", "b", key)

		if len(*sent) != 1 || (*sent)[0] != line || m.actions != nil {
			t.Fatalf("%s: got %v", key, *sent)
		}
	}
}

func Test_given_the_transfer_question_when_the_last_stage_is_picked_then_it_is_sent(t *testing.T) {
	m, sent := recording()

	press(m, "x", "t", "j", "j", "j", "enter")

	if len(*sent) != 1 || (*sent)[0] != `{"command":"fail_transfer","stage":"upload","station":"CP1"}` {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_a_question_of_an_action_when_esc_then_the_actions_are_back_and_esc_again_closes_them(t *testing.T) {
	m, sent := recording()

	back := press(m, "x", "t", "esc")
	closed := press(back, "esc")

	if back.form != nil || back.actions == nil || closed.actions != nil || len(*sent) != 0 {
		t.Fatalf("form %v, actions %v, then %v", back.form, back.actions, closed.actions)
	}
}

func Test_given_a_lost_daemon_when_an_action_runs_then_the_bar_does_not_say_it_was_sent(t *testing.T) {
	m, _ := recording()
	m.send = func(string) error { return errors.New("broken pipe") }

	m = press(m, "x", "x")

	if m.notice != "" || !strings.Contains(m.log.Lines()[len(m.log.Lines())-1].Text, "broken pipe") {
		t.Fatalf("notice %q, log %v", m.notice, m.log)
	}
}

func Test_given_a_station_screen_when_x_then_l_then_the_lock_of_its_connector_breaks_and_the_screen_stays(t *testing.T) {
	m, sent := recording()
	m = press(m, "j", "j", "space")
	*sent = nil

	m = press(m, "x", "l")

	if len(*sent) != 1 || (*sent)[0] != `{"command":"lock_failure","connector":2,"station":"CP1"}` || m.details == nil {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_the_actions_open_at_any_size_then_the_screen_keeps_its_height_and_the_picked_one_shows(t *testing.T) {
	for _, size := range [][2]int{{160, 40}, {160, 12}, {100, 40}, {80, 24}, {60, 14}, {30, 8}, {20, 3}} {
		for _, path := range [][]string{{"x"}, {"z", "x"}, {"space", "x"}, {"x", "b"}, {"x", "t"}, {"space", "x", "t"}} {
			m, _ := recording()
			m = press(sized(m, size[0], size[1]), path...)

			if lines := screen(m, size[0], size[1]); len(lines) != size[1] {
				t.Fatalf("%v %v: got %d lines", size, path, len(lines))
			}
		}
	}
	m, _ := recording()
	m = press(sized(m, 80, 24), "x", "G")

	if text := strings.Join(screen(m, 80, 24), "\n"); !strings.Contains(text, "clear station fault") || !strings.Contains(text, "CP1") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_a_faulted_station_when_rendered_then_its_row_and_the_totals_say_so_until_it_clears(t *testing.T) {
	m, _ := recording()
	m = receive(m, `{"station":"CP1","at":2,"kind":"status_changed","connector":0,"status":"Faulted"}`)
	faulted := strings.Join(screen(m, 100, 40), "\n")

	m = receive(m, `{"station":"CP1","at":3,"kind":"status_changed","connector":0,"status":"Available"}`)

	if !strings.Contains(faulted, "station fault") || !strings.Contains(faulted, "1 faulted") {
		t.Fatalf("got\n%s", faulted)
	}
	if text := strings.Join(screen(m, 100, 40), "\n"); strings.Contains(text, "station fault") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_the_fleet_when_an_action_letter_is_pressed_then_it_runs_without_x(t *testing.T) {
	want := map[string]string{
		"f": `{"command":"fault","connector":2,"station":"CP1"}`,
		"c": `{"command":"clear_fault","connector":2,"station":"CP1"}`,
		"o": `{"command":"disconnect","station":"CP1"}`,
		"F": `{"command":"fault","connector":0,"station":"CP1"}`,
		"C": `{"command":"clear_fault","connector":0,"station":"CP1"}`,
	}

	for key, line := range want {
		m, sent := recording()

		m = press(m, "j", "j", key)

		if len(*sent) != 1 || (*sent)[0] != line || m.actions != nil || !strings.Contains(m.bar(), "sent to CP1") {
			t.Fatalf("%s: sent %v, bar %q", key, *sent, m.bar())
		}
	}
}

func Test_given_the_fleet_when_l_then_no_lock_breaks(t *testing.T) {
	m, sent := recording()

	press(m, "j", "j", "l")

	if len(*sent) != 0 {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_a_station_with_two_connectors_when_f_then_the_actions_say_to_pick_one_and_nothing_is_sent(t *testing.T) {
	m, sent := recording()

	m = press(sized(m, 100, 40), "f")

	if text := strings.Join(screen(m, 100, 40), "\n"); len(*sent) != 0 || !strings.Contains(text, "open the station and pick a connector") {
		t.Fatalf("sent %v in\n%s", *sent, text)
	}
}

func Test_given_a_station_screen_when_c_then_its_connector_fault_clears_and_the_screen_stays(t *testing.T) {
	m, sent := recording()
	m = press(m, "j", "j", "space")
	*sent = nil

	m = press(m, "c")

	if len(*sent) != 1 || (*sent)[0] != `{"command":"clear_fault","connector":2,"station":"CP1"}` || m.details == nil {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_the_fleet_or_a_station_when_t_then_the_question_opens(t *testing.T) {
	for _, path := range [][]string{{"t"}, {"space", "t"}} {
		m, _ := recording()

		m = press(sized(m, 100, 40), path...)

		if text := strings.Join(screen(m, 100, 40), "\n"); !strings.Contains(text, "Which stage should fail next?") {
			t.Fatalf("%v:\n%s", path, text)
		}
	}
}

func Test_given_the_keys_then_the_action_letters_are_listed_but_not_in_the_bar(t *testing.T) {
	for _, path := range [][]string{{"?"}, {"space", "?"}} {
		m, _ := recording()

		m = press(sized(m, 100, 40), path...)

		text := strings.Join(screen(m, 100, 40), "\n")
		bar := press(m, "esc").bar()
		if !strings.Contains(text, "take offline / bring online") || strings.Contains(bar, "offline") {
			t.Fatalf("%v:\n%s\nbar %q", path, text, bar)
		}
	}
}

func Test_given_a_selected_connector_when_an_ev_letter_without_x_then_its_command_is_sent(t *testing.T) {
	want := map[string]string{
		"U": `{"command":"unplug_ev","connector":2,"station":"CP1"}`,
		"e": `{"command":"suspend_ev","connector":2,"station":"CP1"}`,
		"r": `{"command":"resume_ev","connector":2,"station":"CP1"}`,
	}

	for key, line := range want {
		m, sent := recording()

		press(m, "j", "j", key)

		if len(*sent) != 1 || (*sent)[0] != line {
			t.Fatalf("%s: sent %v", key, *sent)
		}
	}
}
