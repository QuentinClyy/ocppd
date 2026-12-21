package station

import (
	"strings"
	"testing"

	tea "charm.land/bubbletea/v2"
)

func Test_given_a_screen_on_another_station_when_one_is_described_then_it_keeps_no_description(t *testing.T) {
	p, _ := Open("CP2", 0)

	p, _ = p.Observe(described)

	if p.described.Vendor != "" {
		t.Fatalf("got %+v", p.described)
	}
}

func Test_given_details_when_j_then_the_driver_keys_act_on_the_next_connector(t *testing.T) {
	r := press(onCP1(), "j", "p")

	if len(r.Send) != 1 || r.Send[0] != `{"command":"plug_in","connector":2,"station":"CP1"}` {
		t.Fatalf("got %v", r.Send)
	}
}

func Test_given_details_when_a_then_the_id_tag_form_opens(t *testing.T) {
	if r := press(onCP1(), "a"); r.Form == nil || r.Screen == nil {
		t.Fatalf("got %+v", r)
	}
}

func Test_given_a_key_edited_when_enter_then_the_new_value_is_sent(t *testing.T) {
	r := press(onCP1(), "tab", "j", "enter", "backspace", "enter")

	want := `{"command":"configure","key":"HeartbeatInterval","station":"CP1","value":"30"}`
	if len(r.Send) != 1 || r.Send[0] != want {
		t.Fatalf("got %v", r.Send)
	}
}

func Test_given_a_key_edited_when_drawn_then_its_old_value_shows(t *testing.T) {
	r := press(onCP1(), "tab", "j", "enter", "backspace")

	if text := view(*r.Screen, 100, 20); !strings.Contains(text, "> 30 ") || !strings.Contains(text, "was 300") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_an_edit_when_text_is_pasted_then_it_is_sent_without_its_newline(t *testing.T) {
	p := press(onCP1(), "tab", "j", "enter").Screen
	p = p.Update(tea.PasteMsg{Content: "0\n"}, online(), 20).Screen

	r := press(*p, "enter")

	if len(r.Send) != 1 || !strings.Contains(r.Send[0], `"value":"3000"`) {
		t.Fatalf("got %v", r.Send)
	}
}

func Test_given_an_edit_when_esc_then_nothing_is_sent_and_the_screen_stays(t *testing.T) {
	r := press(onCP1(), "tab", "j", "enter", "9", "esc")

	if len(r.Send) != 0 || r.Screen == nil || r.Screen.IsTyping() {
		t.Fatalf("got %+v", r)
	}
}

func Test_given_a_read_only_key_when_enter_then_it_is_not_edited(t *testing.T) {
	r := press(onCP1(), "tab", "G", "enter")

	if r.Screen.IsTyping() {
		t.Fatal("editing")
	}
}

func Test_given_a_short_terminal_when_the_last_key_is_picked_then_it_shows(t *testing.T) {
	r := press(onCP1(), "tab", "G")

	if text := view(*r.Screen, 100, 7); !strings.Contains(text, "NumberOfConnectors") || strings.Contains(text, "HeartbeatInterval") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_a_short_terminal_when_the_last_connector_is_picked_then_it_shows(t *testing.T) {
	r := press(onCP1(), "G")

	if text := view(*r.Screen, 100, 5); !strings.Contains(text, "  2    Available") || strings.Contains(text, "vendor") {
		t.Fatalf("got\n%s", text)
	}
}
