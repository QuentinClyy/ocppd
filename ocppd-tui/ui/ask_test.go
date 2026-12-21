package ui

import (
	"strings"
	"testing"

	tea "charm.land/bubbletea/v2"
)

func typed(text string) []string {
	var keys []string
	for _, r := range text {
		keys = append(keys, string(r))
	}
	return keys
}

func keys(groups ...[]string) []string {
	var all []string
	for _, group := range groups {
		all = append(all, group...)
	}
	return all
}

func Test_given_a_selected_station_when_dd_or_d_then_y_then_it_is_removed_and_remove_is_sent(t *testing.T) {
	for _, answer := range []string{"d", "y"} {
		m, sent := recording()

		m = press(m, "d", answer)

		if len(*sent) != 1 || (*sent)[0] != `{"command":"remove","station":"CP1"}` || m.fleet.Stations[0].ID != "CP2" {
			t.Fatalf("%s: sent %v, stations %v", answer, *sent, m.fleet.Stations)
		}
	}
}

func Test_given_the_remove_question_when_n_or_enter_or_esc_then_nothing_is_removed(t *testing.T) {
	for _, key := range []string{"n", "enter", "esc"} {
		m, sent := recording()

		m = press(m, "d", key)

		if len(*sent) != 0 || len(m.fleet.Stations) != 2 || m.form != nil {
			t.Fatalf("%s: sent %v, stations %v", key, *sent, m.fleet.Stations)
		}
	}
}

func Test_given_a_charging_station_when_d_then_the_question_says_a_transaction_is_running(t *testing.T) {
	m := press(sized(charging(), 100, 24), "d")

	text := strings.Join(screen(m, 100, 24), "\n")

	if !strings.Contains(text, "Remove CP1?  1 transaction is running on it") || !strings.Contains(text, "d y yes · n no · esc close") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_Q_then_y_when_pressed_then_shutdown_is_sent(t *testing.T) {
	m, sent := recording()

	m = press(m, "Q", "d")
	if len(*sent) != 0 {
		t.Fatalf("d sent %v", *sent)
	}
	m = press(m, "y")

	if len(*sent) != 1 || (*sent)[0] != `{"command":"shutdown"}` || !m.stopping {
		t.Fatalf("sent %v, stopping %v", *sent, m.stopping)
	}
}

func Test_given_a_selected_connector_when_an_id_tag_is_typed_and_entered_then_authorize_is_sent(t *testing.T) {
	m, sent := recording()

	press(m, keys([]string{"j", "a"}, typed("TAGq"), []string{"enter"})...)

	if len(*sent) != 1 || (*sent)[0] != `{"command":"authorize","connector":1,"id_tag":"TAGq","station":"CP1"}` {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_the_id_tag_question_when_esc_then_nothing_is_sent_and_keys_drive_again(t *testing.T) {
	m, sent := recording()

	m = press(m, "j", "a", "T", "esc", "p")

	if m.form != nil || len(*sent) != 1 || !strings.Contains((*sent)[0], "plug_in") {
		t.Fatalf("sent %v", *sent)
	}
}

func Test_given_a_question_open_when_rendered_at_any_size_then_the_screen_keeps_the_terminal_height(t *testing.T) {
	for _, size := range [][2]int{{80, 24}, {100, 40}, {160, 30}} {
		m := press(sized(charging(), size[0], size[1]), "d")

		if lines := screen(m, size[0], size[1]); len(lines) != size[1] {
			t.Fatalf("%v: got %d lines", size, len(lines))
		}
	}
}

func Test_given_a_selected_connector_when_shift_p_then_the_ev_form_opens_and_ctrl_s_plugs_in(t *testing.T) {
	m, sent := recording()

	m = press(m, "j", "j", "P")
	text := strings.Join(screen(m, 100, 24), "\n")
	press(m, "ctrl+s")

	if !strings.Contains(text, "CP1 · connector 2") || len(*sent) != 1 || (*sent)[0] != `{"command":"plug_in","connector":2,"station":"CP1"}` {
		t.Fatalf("got %v in\n%s", *sent, text)
	}
}

func Test_given_the_spawn_form_when_a_question_mark_or_q_is_typed_then_it_goes_in_the_field(t *testing.T) {
	m, sent := recording()

	press(m, "n", "enter", "?", "q", "ctrl+s", "enter")

	if len(*sent) != 1 || !strings.Contains((*sent)[0], `"prefix":"?q"`) {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_an_open_form_when_the_terminal_shrinks_then_the_focused_field_still_shows(t *testing.T) {
	m, _ := recording()
	m = press(sized(m, 100, 40), "j", "P", "tab", "tab", "tab", "tab", "tab", "tab")

	next, cmd := m.Update(tea.WindowSizeMsg{Width: 60, Height: 12})
	m = settle(next.(Model), cmd)

	if text := strings.Join(screen(m, 60, 12), "\n"); !strings.Contains(text, "dc kW") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_an_open_form_when_the_terminal_is_tiny_then_it_is_cut_to_the_width(t *testing.T) {
	m, _ := recording()

	m = press(sized(m, 10, 6), "j", "P")

	if lines := screen(m, 10, 6); len(lines) != 6 {
		t.Fatalf("got %d lines", len(lines))
	}
}

func Test_given_the_station_list_when_text_is_pasted_then_nothing_acts_on_it(t *testing.T) {
	m, sent := recording()

	next, _ := m.Update(tea.PasteMsg{Content: "Qn"})

	if next.(Model).form != nil || len(*sent) != 0 {
		t.Fatalf("sent %v", *sent)
	}
}
