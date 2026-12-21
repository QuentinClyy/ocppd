package ui

import (
	"strings"
	"testing"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/charmbracelet/x/ansi"
)

func Test_given_each_pane_when_its_keys_open_then_they_are_all_listed_with_the_global_ones(t *testing.T) {
	for _, p := range []pane{fleetPane, logPane} {
		m := sized(twoStations(), 100, 32)
		m.focus = p

		text := strings.Join(screen(press(m, "?"), 100, 32), "\n")

		for _, b := range bindingsFor(p) {
			if !strings.Contains(text, b.Keys) || !strings.Contains(text, b.Help) {
				t.Fatalf("missing %q %q in\n%s", b.Keys, b.Help, text)
			}
		}
	}
}

func Test_given_the_keys_open_when_esc_then_they_close(t *testing.T) {
	m, _ := recording()

	m = press(m, "?", "esc")

	if m.help {
		t.Fatal("still open")
	}
}

func Test_given_any_width_when_the_key_bar_is_built_then_it_fits_and_ends_with_the_key_to_the_rest(t *testing.T) {
	for _, width := range []int{40, 80, 160} {
		bar := ansi.Strip(draw.KeyBar(width, bindingsFor(fleetPane)))

		if ansi.StringWidth(bar) > width || !strings.HasSuffix(bar, "? keys") {
			t.Fatalf("%d: got %q", width, bar)
		}
	}
}

func Test_given_a_small_terminal_when_the_keys_are_scrolled_to_the_end_then_the_last_one_shows(t *testing.T) {
	m := press(sized(twoStations(), 60, 14), "?")
	before := strings.Join(screen(m, 60, 14), "\n")

	m = press(m, "G")

	after := strings.Join(screen(m, 60, 14), "\n")
	if strings.Contains(before, "reset the split") || !strings.Contains(after, "reset the split") {
		t.Fatalf("before\n%s\nafter\n%s", before, after)
	}
}

func Test_given_details_open_when_question_mark_then_their_keys_show_and_esc_returns_to_them(t *testing.T) {
	m := press(sized(charging(), 100, 32), "space", "?")
	text := strings.Join(screen(m, 100, 32), "\n")

	m = press(m, "esc")

	if !strings.Contains(text, "next / previous connector") || strings.Contains(text, "spawn stations") || m.help || m.details == nil {
		t.Fatalf("got\n%s", text)
	}
}

func Test_given_the_config_filter_being_typed_when_question_mark_then_it_is_typed(t *testing.T) {
	m, _ := onConfig()

	m = press(m, "/", "?")

	if m.help {
		t.Fatal("keys opened")
	}
}
