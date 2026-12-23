package drag

import (
	"strings"
	"testing"

	"github.com/charmbracelet/x/ansi"
)

var sampleLines = []string{"zero   | left", "one    | right  ", "two    | more"}

func within(x, y, width, height int) Selection {
	return Selection{Bounds: Rect{X: x, Y: y, Width: width, Height: height}}
}

func Test_given_a_drag_across_lines_when_text_is_picked_then_first_and_last_lines_are_cut_and_trailing_spaces_dropped(t *testing.T) {
	s := within(9, 0, 8, 3)
	s.From, s.To = Point{11, 0}, Point{12, 2}

	got := s.Text(sampleLines)

	if want := "ft\nright\nmore"; got != want {
		t.Fatalf("got %q, want %q", got, want)
	}
}

func Test_given_a_drag_that_goes_backwards_when_text_is_picked_then_it_reads_forwards(t *testing.T) {
	s := within(0, 0, 6, 3)
	s.From, s.To = Point{2, 1}, Point{0, 0}

	if got := s.Text(sampleLines); got != "zero\none" {
		t.Fatalf("got %q", got)
	}
}

func Test_given_styled_wide_text_when_picked_then_columns_count_cells_and_styles_are_dropped(t *testing.T) {
	s := within(0, 0, 10, 1)
	s.From, s.To = Point{1, 0}, Point{3, 0}

	if got := s.Text([]string{"\x1b[31mあい\x1b[0mxyz"}); got != "あい" {
		t.Fatalf("got %q", got)
	}
}

func Test_given_a_live_selection_when_highlighted_then_the_text_is_unchanged_and_only_the_span_is_styled(t *testing.T) {
	s := within(0, 0, 14, 3)
	s.From, s.To, s.Live = Point{2, 1}, Point{4, 1}, true

	shown := s.Highlight(sampleLines)

	if ansi.Strip(strings.Join(shown, "\n")) != strings.Join(sampleLines, "\n") || shown[0] != sampleLines[0] || shown[1] == sampleLines[1] {
		t.Fatalf("got %q", shown)
	}
}
