package ui

import (
	"fmt"
	"strings"
	"testing"

	tea "charm.land/bubbletea/v2"
)

func focusedLog(count int) Model {
	return press(withLog(sized(twoStations(), 80, 24), count), "ctrl+j")
}

func pressCmd(m Model, keys ...string) (Model, tea.Cmd) {
	var cmd tea.Cmd
	for _, key := range keys {
		m, cmd = m.key(keyMsg(key))
	}
	return m, cmd
}

func Test_given_a_raised_log_cursor_when_a_line_arrives_then_the_cursor_stays_on_its_line(t *testing.T) {
	m := press(focusedLog(50), "k", "k")

	m = m.addLog(entry{text: "newest"})

	if m.shownLog()[len(m.shownLog())-1-m.logCursor].text != "line 47" {
		t.Fatalf("got cursor %d", m.logCursor)
	}
}

func Test_given_the_log_cursor_on_the_newest_line_when_a_line_arrives_then_it_follows_the_tail(t *testing.T) {
	m := focusedLog(50)

	m = m.addLog(entry{text: "newest"})

	if m.logCursor != 0 {
		t.Fatalf("got %d", m.logCursor)
	}
}

func Test_given_a_selection_when_y_then_the_lines_are_copied_oldest_first(t *testing.T) {
	m := press(focusedLog(50), "k", "V", "k", "k")

	m, cmd := pressCmd(m, "y")

	if cmd == nil || fmt.Sprint(cmd()) != "line 46\nline 47\nline 48" || m.isSelecting || m.notice != "3 lines copied" {
		t.Fatalf("got visual %v, notice %q", m.isSelecting, m.notice)
	}
}

func Test_given_a_selection_when_a_line_arrives_then_the_selection_keeps_its_lines(t *testing.T) {
	m := press(focusedLog(50), "V", "k")

	m = m.addLog(entry{text: "newest"})

	_, cmd := pressCmd(m, "y")
	if cmd == nil || fmt.Sprint(cmd()) != "line 48\nline 49" {
		t.Fatal("selection moved")
	}
}

func Test_given_a_selection_when_the_filter_changes_then_it_ends_and_the_cursor_returns_to_the_newest_line(t *testing.T) {
	m := press(focusedLog(50), "V", "k")

	m = press(m, "/", "l", "enter")

	if m.isSelecting || m.logCursor != 0 {
		t.Fatalf("got visual %v, cursor %d", m.isSelecting, m.logCursor)
	}
}

func Test_given_a_copy_when_rendered_then_the_bar_says_how_many_lines(t *testing.T) {
	m := press(focusedLog(50), "V", "k", "y")

	lines := screen(m, 80, 24)

	if !strings.Contains(lines[len(lines)-1], "✔ 2 lines copied") {
		t.Fatalf("got %q", lines[len(lines)-1])
	}
}
