package form

import (
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
	"time"

	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/charmbracelet/x/ansi"
)

func opened(f *Form) *Form {
	settle(f, f.Init(100, 28))
	return f
}

func settle(f *Form, cmd tea.Cmd) {
	if cmd == nil || strings.Contains(runtime.FuncForPC(reflect.ValueOf(cmd).Pointer()).Name(), "Blink") {
		return
	}
	msg := cmd()
	if commands := reflect.ValueOf(msg); commands.Kind() == reflect.Slice && commands.Type().Elem() == reflect.TypeFor[tea.Cmd]() {
		for index := range commands.Len() {
			settle(f, commands.Index(index).Interface().(tea.Cmd))
		}
		return
	}
	settle(f, f.Update(msg))
}

var named = map[string]tea.KeyPressMsg{
	"enter":     {Code: tea.KeyEnter},
	"esc":       {Code: tea.KeyEscape},
	"tab":       {Code: tea.KeyTab},
	"shift+tab": {Code: tea.KeyTab, Mod: tea.ModShift},
	"right":     {Code: tea.KeyRight},
	"ctrl+s":    {Code: 's', Mod: tea.ModCtrl},
	"backspace": {Code: tea.KeyBackspace},
	"alt+esc":   {Code: tea.KeyEscape, Mod: tea.ModAlt},
}

func typeIn(f *Form, keys ...string) {
	for _, key := range keys {
		if msg, ok := named[key]; ok {
			settle(f, f.Update(msg))
			continue
		}
		for _, r := range key {
			settle(f, f.Update(tea.KeyPressMsg{Code: r, Text: string(r)}))
		}
	}
}

func shown(f *Form) string {
	return ansi.Strip(strings.Join(f.Lines(), "\n"))
}

func sent(t *testing.T, f *Form, want string) {
	t.Helper()
	if !f.Closed() || f.Line() != want {
		t.Fatalf("closed %v\ngot  %s\nwant %s\n%s", f.Closed(), f.Line(), want, shown(f))
	}
}

func Test_given_the_spawn_form_when_skipped_to_confirm_and_entered_then_one_default_station(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "ctrl+s", "enter")

	sent(t, f, `{"command":"spawn","count":1,"ocpp":"1.6","prefix":"CP"}`)
}

func Test_given_a_prefix_and_count_when_spawned_then_they_are_in_the_line(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "enter", "CS", "enter", "3", "enter", "secret", "ctrl+s", "enter")

	sent(t, f, `{"command":"spawn","count":3,"ocpp":"1.6","password":"secret","prefix":"CS"}`)
}

func Test_given_a_list_when_spawned_then_each_station_has_an_id_and_an_optional_password(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "l", "enter", "CP1 secret", "enter", "CP2", "ctrl+s", "enter")

	sent(t, f, `{"command":"spawn","ocpp":"1.6","stations":[{"id":"CP1","password":"secret"},{"id":"CP2"}]}`)
}

func Test_given_a_list_when_enter_on_an_empty_line_then_the_model_is_asked(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "l", "enter", "CP1", "enter", "CP2", "enter")
	list := shown(f)
	typeIn(f, "enter")

	if !strings.Contains(list, "2 stations") || !strings.Contains(shown(f), "What kind of station?") {
		t.Fatalf("got\n%s\nthen\n%s", list, shown(f))
	}
}

func Test_given_a_list_when_backspace_on_an_empty_line_then_the_last_station_is_edited(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "l", "enter", "CP1", "enter", "CP2 secret", "enter", "backspace", "s", "ctrl+s", "enter")

	sent(t, f, `{"command":"spawn","ocpp":"1.6","stations":[{"id":"CP1"},{"id":"CP2","password":"secrets"}]}`)
}

func Test_given_a_listed_id_when_entered_again_then_it_is_refused_and_stays_in_the_input(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "l", "enter", "CP1", "enter", "CP1", "enter")

	if text := shown(f); !strings.Contains(text, "CP1 is already in the list") || !strings.Contains(text, "> CP1") || !strings.Contains(text, "1 station") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_lines_pasted_in_the_list_when_spawned_then_each_is_a_station(t *testing.T) {
	for _, newline := range []string{"\n", "\r", "\r\n"} {
		f := opened(Spawn("ws://daemon", ""))
		typeIn(f, "l", "enter")

		settle(f, f.Update(tea.PasteMsg{Content: strings.Join([]string{"CP1\tsecret", "", "CP2", ""}, newline)}))
		typeIn(f, "ctrl+s", "enter")

		sent(t, f, `{"command":"spawn","ocpp":"1.6","stations":[{"id":"CP1","password":"secret"},{"id":"CP2"}]}`)
	}
}

func Test_given_a_pasted_line_already_listed_when_pasted_then_it_waits_in_the_input_and_the_others_are_added(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))
	typeIn(f, "l", "enter", "CP1", "enter")

	settle(f, f.Update(tea.PasteMsg{Content: "CP1\nCP2\n"}))

	if text := shown(f); !strings.Contains(text, "> CP1") || !strings.Contains(text, "2 stations") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_more_stations_than_rows_when_listed_then_the_newest_and_the_input_show(t *testing.T) {
	f := Spawn("ws://daemon", "")
	settle(f, f.Init(80, 16))
	typeIn(f, "l", "enter")

	settle(f, f.Update(tea.PasteMsg{Content: "CP1\nCP2\nCP3\nCP4\nCP5\nCP6\nCP7\nCP8\nCP9\n"}))
	typeIn(f, "CP10")

	text := shown(f)
	for _, want := range []string{"CP7", "CP9", "> CP10", "9 stations"} {
		if !strings.Contains(text, want) {
			t.Fatalf("no %q in\n%s", want, text)
		}
	}
}

func Test_given_every_step_answered_when_spawned_then_every_field_is_in_the_line(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "enter", "tab", "tab", "enter",
		"l", "enter", "ACME", "enter", "WB22", "enter", "2", "enter", "enter", "enter",
		"400", "enter", "3", "enter", "16", "enter",
		"ws://csms/ocpp", "enter", "enter", "l", "enter", "enter")

	sent(t, f, `{"command":"spawn","connect":false,"connectors":2,"count":1,"csms":"ws://csms/ocpp","max_current_a":16,"model":"WB22","ocpp":"2.0.1","phases":3,"prefix":"CP","vendor":"ACME","voltage_v":400}`)
}

func Test_given_phases_typed_for_ac_when_switched_to_dc_then_phases_are_left_out(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))
	typeIn(f, "enter", "tab", "tab", "enter", "tab", "tab", "tab", "tab", "tab", "enter", "tab", "3")

	typeIn(f, "esc", "shift+tab", "l", "ctrl+s", "enter")

	sent(t, f, `{"command":"spawn","count":1,"current":"dc","ocpp":"1.6","prefix":"CP"}`)
}

func Test_given_an_empty_list_when_skipped_then_the_form_stays_with_an_error(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "l", "ctrl+s")

	if f.Closed() || !strings.Contains(shown(f), "add at least one station id") {
		t.Fatalf("got\n%s", shown(f))
	}
}

func Test_given_a_field_that_is_not_a_number_when_entered_then_the_error_names_it(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "enter", "tab", "tab", "enter", "tab", "tab", "tab", "tab", "tab", "enter", "high", "enter")

	if !strings.Contains(shown(f), "voltage V must be a number") {
		t.Fatalf("got\n%s", shown(f))
	}
}

func Test_given_an_invalid_field_before_the_focused_one_when_skipped_then_typing_fixes_it(t *testing.T) {
	f := opened(Plug(command.Target{Station: "CP1", Connector: 1}))
	typeIn(f, "tab", "x", "shift+tab", "ctrl+s")

	typeIn(f, "tab")
	settle(f, f.Update(tea.KeyPressMsg{Code: tea.KeyBackspace}))
	typeIn(f, "50", "ctrl+s")

	sent(t, f, `{"command":"plug_in","connector":1,"ev":{"soc":0.5},"station":"CP1"}`)
}

func Test_given_a_step_when_esc_and_back_then_what_was_typed_is_kept(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))
	typeIn(f, "enter", "CS")

	typeIn(f, "esc")
	previous := shown(f)
	typeIn(f, "enter")

	if !strings.Contains(previous, "How do you want to name") || !strings.Contains(shown(f), "> CS") {
		t.Fatalf("got\n%s\nthen\n%s", previous, shown(f))
	}
}

func Test_given_a_refused_field_when_esc_then_the_step_stays_with_its_error(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))
	typeIn(f, "enter", "tab", "ten", "enter")

	typeIn(f, "esc")

	if f.Closed() || !strings.Contains(shown(f), "count must be a whole number from 1") {
		t.Fatalf("got\n%s", shown(f))
	}
}

func Test_given_a_narrow_terminal_when_a_form_is_drawn_then_values_go_under_their_labels(t *testing.T) {
	f := Plug(command.Target{Station: "CP1", Connector: 1})
	settle(f, f.Init(24, 40))

	typeIn(f, "tab", "35")

	for _, want := range []string{"capacity kWh\n   > 60", "│ soc %", "│ > 35"} {
		if text := regexp.MustCompile(` +\n`).ReplaceAllString(shown(f), "\n"); !strings.Contains(text, want) {
			t.Fatalf("no %q in\n%s", want, text)
		}
	}
	for _, line := range f.Lines()[2:] {
		if ansi.StringWidth(line) > 24 {
			t.Fatalf("%d columns: %q", ansi.StringWidth(line), ansi.Strip(line))
		}
	}
}

func Test_given_a_later_step_when_esc_twice_quickly_then_the_form_closes_without_a_line(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "ctrl+s", "esc", "esc")

	sent(t, f, "")
}

func Test_given_a_later_step_when_esc_twice_slowly_then_it_goes_back_two_steps(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "ctrl+s", "esc")
	f.escaped = time.Now().Add(-time.Second)
	typeIn(f, "esc")

	if f.Closed() || !strings.Contains(shown(f), "What does each connector supply?") {
		t.Fatalf("closed %v\n%s", f.Closed(), shown(f))
	}
}

func Test_given_a_later_step_when_the_terminal_joins_two_escs_then_the_form_closes(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "ctrl+s", "alt+esc")

	sent(t, f, "")
}

func Test_given_the_confirm_step_when_drawn_then_it_sums_up_the_stations_and_shows_the_line(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "enter", "tab", "10", "ctrl+s")

	for _, want := range []string{"Spawn 10 stations?", "CP1 to CP10", "1.6 · ac · 1 connector", "230 V × 32 A on 1 phase, 7.4 kW",
		`{"command":"spawn","count":10,"ocpp":"1.6","prefix":"CP"}`, "✔ connection   ● confirm"} {
		if !strings.Contains(shown(f), want) {
			t.Fatalf("no %q in\n%s", want, shown(f))
		}
	}
}

func Test_given_cancel_chosen_when_entered_then_nothing_is_sent(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "ctrl+s", "l", "enter")

	sent(t, f, "")
}

func Test_given_the_electrical_step_when_a_field_changes_then_the_rating_follows(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))
	typeIn(f, "enter", "tab", "tab", "enter", "tab", "tab", "tab", "tab", "tab", "enter")
	before := shown(f)

	typeIn(f, "tab", "3")

	if !strings.Contains(before, "= 7.4 kW per connector") || !strings.Contains(shown(f), "= 22.1 kW per connector") {
		t.Fatalf("got\n%s\nthen\n%s", before, shown(f))
	}
}

func Test_given_the_plug_form_when_skipped_then_the_default_ev_is_plugged_in(t *testing.T) {
	f := opened(Plug(command.Target{Station: "CP1", Connector: 2}))

	typeIn(f, "ctrl+s")

	sent(t, f, `{"command":"plug_in","connector":2,"station":"CP1"}`)
}

func Test_given_ev_fields_when_plugged_in_then_percents_are_fractions(t *testing.T) {
	f := opened(Plug(command.Target{Station: "CP1", Connector: 1}))

	typeIn(f, "tab", "10", "tab", "80", "tab", "tab", "tab", "1", "tab", "270", "enter")

	sent(t, f, `{"command":"plug_in","connector":1,"ev":{"ac_phases":1,"dc_kw":270,"soc":0.1,"target_soc":0.8},"station":"CP1"}`)
}

func Test_given_the_id_tag_prompt_when_a_tag_is_pasted_and_entered_then_it_is_presented(t *testing.T) {
	f := opened(IDTag(command.Target{Station: "CP1", Connector: 1}))

	settle(f, f.Update(tea.PasteMsg{Content: "TAG1\n"}))
	typeIn(f, "enter")

	sent(t, f, `{"command":"authorize","connector":1,"id_tag":"TAG1","station":"CP1"}`)
}

func Test_given_an_empty_id_tag_when_entered_then_nothing_is_sent(t *testing.T) {
	f := opened(IDTag(command.Target{Station: "CP1", Connector: 1}))

	typeIn(f, "enter")

	sent(t, f, "")
}

func Test_given_a_question_when_y_or_l_then_only_yes_sends_the_line(t *testing.T) {
	for keys, want := range map[string]string{"y": "line", "n": "", "h enter": "line", "enter": ""} {
		f := opened(Confirm("Remove CP1?", "", "line"))

		typeIn(f, strings.Fields(keys)...)

		sent(t, f, want)
	}
}

func Test_given_a_short_terminal_when_the_last_field_is_focused_then_it_shows(t *testing.T) {
	f := Plug(command.Target{Station: "CP1", Connector: 1})
	settle(f, f.Init(80, 10))

	typeIn(f, "tab", "tab", "tab", "tab", "tab", "tab")

	if !strings.Contains(shown(f), "dc kW") || strings.Contains(shown(f), "capacity") {
		t.Fatalf("got\n%s", shown(f))
	}
}

func Test_given_the_form_when_its_hints_are_drawn_then_previous_shows_only_from_the_second_field(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))
	first := ansi.Strip(f.Hints())

	typeIn(f, "enter")

	if second := ansi.Strip(f.Hints()); strings.Contains(first, "⇧tab") || !strings.Contains(second, "⇧tab previous") {
		t.Fatalf("got %q then %q", first, second)
	}
}

func Test_given_80_columns_when_any_step_is_open_then_its_hints_fit(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	for !f.Closed() {
		if hints := f.Hints(); ansi.StringWidth(hints) > 80 {
			t.Fatalf("%d columns: %q", ansi.StringWidth(hints), ansi.Strip(hints))
		}
		typeIn(f, "enter")
	}
}

func Test_given_every_step_when_drawn_then_no_field_has_a_color_of_its_own(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))
	typeIn(f, "enter", "tab", "2", "enter")

	for !f.Closed() {
		view := strings.Join(f.Lines(), "\n")
		for _, fixed := range []string{"[37m", "[30m", "[38;5;"} {
			if strings.Contains(view, fixed) {
				t.Fatalf("%s in %q", fixed, view)
			}
		}
		typeIn(f, "enter")
	}
}

func Test_given_the_form_when_only_tab_is_pressed_then_it_stops_on_the_last_step(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	for range 30 {
		typeIn(f, "tab")
	}

	if f.Closed() || !strings.Contains(shown(f), "Spawn 1 station?") {
		t.Fatalf("closed %v\n%s", f.Closed(), shown(f))
	}
}

func Test_given_a_chosen_option_when_drawn_then_its_chip_is_not_bold_which_would_brighten_only_the_word(t *testing.T) {
	f := opened(Confirm("Remove CP1?", "", "line"))

	chip := f.Lines()[1]

	if !strings.Contains(chip, "36") || strings.Contains(chip, "[1m") || strings.Contains(chip, "[1;") {
		t.Fatalf("got %q", chip)
	}
}

func Test_given_a_socket_cable_chosen_when_spawned_then_it_is_in_the_line(t *testing.T) {
	f := opened(Spawn("ws://daemon", ""))

	typeIn(f, "enter", "tab", "tab", "enter", "tab", "tab", "tab", "tab", "tab", "l", "enter", "enter", "enter", "enter", "enter", "enter", "enter", "enter", "enter")

	sent(t, f, `{"cable":"socket","command":"spawn","count":1,"ocpp":"1.6","prefix":"CP"}`)
}
