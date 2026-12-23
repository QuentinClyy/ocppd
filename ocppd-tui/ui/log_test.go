package ui

import (
	"fmt"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/logpane"
	"strings"
	"testing"

	tea "charm.land/bubbletea/v2"
	"github.com/charmbracelet/x/ansi"
)

func texts(m Model) []string {
	var lines []string
	for _, e := range m.log.Shown(m.logFilter()) {
		lines = append(lines, e.Text)
	}
	return lines
}

func logOf(lines ...logpane.Line) logpane.Pane {
	var p logpane.Pane
	for _, l := range lines {
		p = p.Add(l, logpane.Filter{})
	}
	return p
}

func withLog(m Model, count int) Model {
	for n := range count {
		m.log = m.log.Add(logpane.Note(fmt.Sprintf("line %d", n)), logpane.Filter{})
	}
	return m
}

func Test_given_a_mixed_log_when_filtered_by_the_selected_station_then_only_its_lines(t *testing.T) {
	m, _ := recording()
	m.log = logOf(logpane.Line{Station: "CP1", Text: "a"}, logpane.Line{Station: "CP2", Text: "b"}, logpane.Line{Text: "stderr"}, logpane.Line{Station: "CP1", Text: "c"})

	m = press(m, "l")

	if lines := texts(m); strings.Join(lines, ",") != "a,c" {
		t.Fatalf("got %v", lines)
	}
}

func Test_given_a_long_log_when_ctrl_u_then_ctrl_d_then_the_cursor_is_back_on_the_newest_line(t *testing.T) {
	m := focusedLog(50)

	up := press(m, "ctrl+u")
	down := press(up, "ctrl+d")

	if up.log.Cursor() != 4 || down.log.Cursor() != 0 {
		t.Fatalf("got up %d, down %d", up.log.Cursor(), down.log.Cursor())
	}
}

func Test_given_a_mixed_log_when_not_filtered_then_every_line(t *testing.T) {
	m, _ := recording()
	m.log = logOf(logpane.Line{Station: "CP1", Text: "a"}, logpane.Line{Text: "stderr"})

	lines := texts(m)

	if strings.Join(lines, ",") != "a,stderr" {
		t.Fatalf("got %v", lines)
	}
}

func Test_given_a_long_log_when_the_wheel_scrolls_up_over_it_then_older_lines_by_three(t *testing.T) {
	m := withLog(sized(manyStations(1), 80, 24), 50)
	logY, _ := content(m, logPane)

	m = wheelAt(m, tea.MouseWheelUp, 10, logY, 1)

	if m.log.Offset() != 3 {
		t.Fatalf("got %d", m.log.Offset())
	}
}

func Test_given_a_long_log_when_the_wheel_scrolls_far_up_then_the_first_line_tops_a_full_pane(t *testing.T) {
	m := withLog(sized(manyStations(1), 80, 24), 50)
	logY, logRows := content(m, logPane)

	m = wheelAt(m, tea.MouseWheelUp, 10, logY, 100)

	if m.log.Offset() != 50-logRows {
		t.Fatalf("got offset %d, want %d", m.log.Offset(), 50-logRows)
	}
	lines := strings.Split(ansi.Strip(render(m)), "\n")
	if !strings.HasPrefix(lines[logY], "  line 0") || !strings.HasPrefix(lines[logY+logRows-1], fmt.Sprintf("  line %d", logRows-1)) {
		t.Fatalf("got %q .. %q", lines[logY], lines[logY+logRows-1])
	}
}

func Test_given_the_bottom_of_the_log_when_the_wheel_scrolls_down_then_it_stays_at_the_bottom(t *testing.T) {
	m := withLog(sized(manyStations(1), 80, 24), 50)
	logY, _ := content(m, logPane)

	m = wheelAt(m, tea.MouseWheelDown, 10, logY, 1)

	if m.log.Offset() != 0 {
		t.Fatalf("got %d", m.log.Offset())
	}
}

func Test_given_a_scrolled_up_log_when_a_line_arrives_then_the_view_stays_on_the_same_lines(t *testing.T) {
	m := withLog(sized(manyStations(1), 80, 24), 50)
	logY, _ := content(m, logPane)
	m = wheelAt(m, tea.MouseWheelUp, 10, logY, 1)

	m = m.addLog(logpane.Note("newest"))

	if m.log.Offset() != 4 {
		t.Fatalf("got %d", m.log.Offset())
	}
}

func Test_given_the_log_at_its_bottom_when_a_line_arrives_then_it_follows_the_tail(t *testing.T) {
	m := withLog(sized(manyStations(1), 80, 24), 50)

	m = m.addLog(logpane.Note("newest"))

	if m.log.Offset() != 0 {
		t.Fatalf("got %d", m.log.Offset())
	}
}

func Test_given_the_log_of_a_station_when_h_then_every_line_shows_again(t *testing.T) {
	m := twoStations()
	m.log = logOf(logpane.Line{Station: "CP1", Text: "a"}, logpane.Line{Station: "CP2", Text: "b"})

	one := press(m, "l")
	all := press(one, "h")

	if len(one.log.Shown(one.logFilter())) != 1 || len(all.log.Shown(all.logFilter())) != 2 {
		t.Fatalf("got %d then %d", len(one.log.Shown(one.logFilter())), len(all.log.Shown(all.logFilter())))
	}
}
