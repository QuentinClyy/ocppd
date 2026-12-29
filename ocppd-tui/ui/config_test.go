package ui

import (
	"strings"
	"testing"
)

const configured = `{"station":"CP1","at":1,"kind":"station_described","ocpp":"1.6","vendor":"ocppd","model":"sim","firmware_version":"0.3.1","csms":"ws://csms/CP1","data_transfer_vendors":["com.example"],"configuration":[` +
	`{"key":"AuthorizationKey","readonly":false},` +
	`{"key":"HeartbeatInterval","readonly":false,"value":"300"},` +
	`{"key":"LocalAuthorizeOffline","readonly":false,"value":"true"},` +
	`{"key":"NumberOfConnectors","readonly":true,"value":"2"}]}`

func onConfig() (Model, *[]string) {
	m, sent := recording()
	m = receive(press(sized(m, 100, 30), "space"), configured)
	m = press(m, "l")
	*sent = nil
	return m, sent
}

func Test_given_details_open_when_tab_then_the_config_tab_lists_every_key_and_the_simulator_settings(t *testing.T) {
	m, _ := onConfig()

	text := strings.Join(screen(m, 100, 30), "\n")

	for _, want := range []string{"1 / 4", "HeartbeatInterval", "300", "write-only", "NumberOfConnectors", "SIMULATOR", "ws://csms", "data_transfer_vendors", "com.example"} {
		if !strings.Contains(text, want) {
			t.Fatalf("no %q in\n%s", want, text)
		}
	}
}

func Test_given_a_boolean_key_when_space_then_its_opposite_is_configured(t *testing.T) {
	m, sent := onConfig()

	press(m, "j", "j", "space")

	want := `{"command":"configure","key":"LocalAuthorizeOffline","station":"CP1","value":"false"}`
	if len(*sent) != 1 || (*sent)[0] != want {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_a_filter_when_typed_then_only_matching_keys_show(t *testing.T) {
	m, _ := onConfig()

	m = press(m, keys([]string{"/"}, typed("heart"), []string{"enter"})...)

	text := strings.Join(screen(m, 100, 30), "\n")
	if !strings.Contains(text, "HeartbeatInterval") || strings.Contains(text, "NumberOfConnectors") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_the_config_tab_when_the_key_changes_then_its_new_value_shows(t *testing.T) {
	m, _ := onConfig()

	m = receive(m, `{"station":"CP1","at":2,"kind":"configuration_changed","key":"HeartbeatInterval","value":"60"}`)

	if text := strings.Join(screen(m, 100, 30), "\n"); !strings.Contains(text, " 60 ") && !strings.Contains(text, " 60\n") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_the_config_tab_when_a_change_is_refused_then_the_reason_shows(t *testing.T) {
	m, _ := onConfig()

	m = receive(m, `{"station":"CP1","at":2,"kind":"intent_rejected","reason":"HeartbeatInterval refused (Rejected)"}`)

	if text := strings.Join(screen(m, 100, 30), "\n"); !strings.Contains(text, "  HeartbeatInterval refused (Rejected)") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_a_variable_with_an_instance_when_it_changes_then_the_station_is_described_again(t *testing.T) {
	m, sent := onConfig()

	receive(m, `{"station":"CP1","at":2,"kind":"variable_changed","component":"EVSE","variable":"Power","value":"7"}`)

	if len(*sent) != 1 || (*sent)[0] != `{"command":"describe","station":"CP1"}` {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_a_station_that_is_not_up_when_a_read_only_key_is_edited_then_configure_is_sent(t *testing.T) {
	m, sent := onConfig()

	press(m, "G", "enter", "backspace", "4", "enter")

	want := `{"command":"configure","key":"NumberOfConnectors","station":"CP1","value":"4"}`
	if len(*sent) != 1 || (*sent)[0] != want {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_a_station_that_is_not_up_when_the_csms_row_is_edited_then_set_csms_is_sent_without_the_id(t *testing.T) {
	m, sent := onConfig()

	press(m, keys([]string{"tab", "enter", "ctrl+u"}, typed("ws://other"), []string{"enter"})...)

	want := `{"command":"set_csms","station":"CP1","url":"ws://other"}`
	if len(*sent) != 1 || (*sent)[0] != want {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_the_simulator_side_when_the_vendors_are_edited_then_the_listed_ones_are_sent(t *testing.T) {
	m, sent := onConfig()

	press(m, keys([]string{"tab", "j", "enter", "ctrl+u"}, typed("com.a, ,com.b"), []string{"enter"})...)

	want := `{"command":"set_data_transfer_vendors","station":"CP1","vendors":["com.a","com.b"]}`
	if len(*sent) != 1 || (*sent)[0] != want {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_the_config_tab_when_the_vendors_change_then_the_station_is_described_again(t *testing.T) {
	m, sent := onConfig()

	receive(m, `{"station":"CP1","at":2,"kind":"data_transfer_vendors_changed","vendors":[]}`)

	if len(*sent) != 1 || (*sent)[0] != `{"command":"describe","station":"CP1"}` {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_a_wide_terminal_when_the_config_tab_shows_then_the_simulator_settings_sit_beside_the_keys(t *testing.T) {
	m, _ := onConfig()

	lines := screen(m, 160, 30)

	for _, line := range lines {
		if strings.Contains(line, "AuthorizationKey") && strings.Contains(line, "csms") {
			return
		}
	}
	t.Fatalf("no line with both sides in\n%s", strings.Join(lines, "\n"))
}

func Test_given_a_short_narrow_terminal_when_the_simulator_side_is_picked_then_the_picked_row_shows(t *testing.T) {
	for _, height := range []int{10, 12, 13, 14} {
		m, _ := onConfig()

		text := strings.Join(screen(press(m, "tab", "j"), 100, height), "\n")

		if !strings.Contains(text, "data_transfer_vendors") {
			t.Fatalf("height %d, picked row not in\n%s", height, text)
		}
	}
}
