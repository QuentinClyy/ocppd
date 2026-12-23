package ui

import (
	"strings"
	"testing"

	"github.com/charmbracelet/x/ansi"
)

func Test_given_any_layout_when_tab_or_shift_tab_then_the_other_pane_takes_focus(t *testing.T) {
	for _, width := range []int{80, 160} {
		for _, key := range []string{"tab", "shift+tab"} {
			log := press(sized(twoStations(), width, 30), key)
			fleet := press(log, key)

			if log.focus != logPane || fleet.focus != fleetPane {
				t.Fatalf("%d %s: got %v then %v", width, key, log.focus, fleet.focus)
			}
		}
	}
}

func Test_given_the_log_focused_when_k_then_the_log_cursor_moves_and_the_fleet_cursor_stays(t *testing.T) {
	m := press(withLog(sized(twoStations(), 80, 24), 50), "tab")

	m = press(m, "k", "k")

	if m.log.Cursor() != 2 || m.stations.Cursor() != 0 {
		t.Fatalf("got log cursor %d, cursor %d", m.log.Cursor(), m.stations.Cursor())
	}
}

func Test_given_the_log_focused_when_g_then_the_oldest_line_tops_the_pane(t *testing.T) {
	m := press(withLog(sized(twoStations(), 80, 24), 50), "tab")
	_, logRows := content(m, logPane)

	m = press(m, "g")

	if m.log.Offset() != 50-logRows || m.stations.Cursor() != 0 {
		t.Fatalf("got offset %d, cursor %d", m.log.Offset(), m.stations.Cursor())
	}
}

func Test_given_a_scrolled_log_focused_when_G_then_it_follows_the_tail(t *testing.T) {
	m := press(withLog(sized(twoStations(), 80, 24), 50), "tab", "k", "k")

	m = press(m, "G")

	if m.log.Offset() != 0 {
		t.Fatalf("got %d", m.log.Offset())
	}
}

func Test_given_the_log_focused_when_x_then_no_actions_open(t *testing.T) {
	m, sent := recording()
	m = press(sized(m, 80, 24), "tab")

	m = press(m, "x")

	if m.actions != nil || len(*sent) != 0 {
		t.Fatalf("got %v", *sent)
	}
}

func Test_given_a_wide_screen_when_plus_then_the_fleet_widens_by_four_columns(t *testing.T) {
	m := sized(twoStations(), 160, 30)
	before := m.fleetSize()

	m = press(m, "+")

	if m.fleetSize() != before+4 {
		t.Fatalf("got %d, want %d", m.fleetSize(), before+4)
	}
}

func Test_given_the_log_focused_on_a_narrow_screen_when_plus_then_the_log_gains_a_row(t *testing.T) {
	m := press(sized(manyStations(10), 80, 24), "tab")
	_, before := content(m, logPane)

	m = press(m, "+")

	if _, after := content(m, logPane); after != before+1 {
		t.Fatalf("got %d, want %d", after, before+1)
	}
}

func Test_given_a_wide_screen_when_plus_many_times_then_the_log_keeps_its_minimum_width(t *testing.T) {
	m := sized(twoStations(), 160, 30)

	for range 50 {
		m = press(m, "+")
	}

	if log, _ := m.layout().find(logPane); log.width != minPaneColumns {
		t.Fatalf("got %d", log.width)
	}
}

func Test_given_a_resized_split_when_equals_then_the_default_split_returns(t *testing.T) {
	m := sized(twoStations(), 160, 30)
	before := m.fleetSize()
	m = press(m, "+", "+")

	m = press(m, "=")

	if m.fleetSize() != before {
		t.Fatalf("got %d, want %d", m.fleetSize(), before)
	}
}

func Test_given_the_fleet_focused_when_z_then_only_the_fleet_shows(t *testing.T) {
	m := sized(twoStations(), 80, 24)

	m = press(m, "z")

	if text := strings.Join(screen(m, 80, 24), "\n"); strings.Contains(text, "all stations") || !strings.Contains(text, "CP2") {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_a_zoomed_fleet_when_tab_on_a_wide_screen_then_only_the_log_shows(t *testing.T) {
	m := press(sized(twoStations(), 160, 30), "z")

	m = press(m, "tab")

	if text := ansi.Strip(render(m)); !strings.Contains(text, "all stations") || strings.Contains(text, "CP2") {
		t.Fatalf("got\n%s", text)
	}
}
