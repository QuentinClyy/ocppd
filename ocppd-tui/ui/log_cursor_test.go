package ui

import (
	"fmt"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/logpane"
	"strings"
	"testing"

	tea "charm.land/bubbletea/v2"
)

func focusedLog(count int) Model {
	return press(withLog(sized(twoStations(), 80, 24), count), "tab")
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

	m = m.addLog(logpane.Note("newest"))

	if m.log.Shown(m.logFilter())[len(m.log.Shown(m.logFilter()))-1-m.log.Cursor()].Text != "line 47" {
		t.Fatalf("got cursor %d", m.log.Cursor())
	}
}

func Test_given_the_log_cursor_on_the_newest_line_when_a_line_arrives_then_it_follows_the_tail(t *testing.T) {
	m := focusedLog(50)

	m = m.addLog(logpane.Note("newest"))

	if m.log.Cursor() != 0 {
		t.Fatalf("got %d", m.log.Cursor())
	}
}

func Test_given_a_selection_when_y_then_the_lines_are_copied_oldest_first(t *testing.T) {
	m := press(focusedLog(50), "k", "V", "k", "k")

	m, cmd := pressCmd(m, "y")

	if cmd == nil || fmt.Sprint(cmd()) != "line 46\nline 47\nline 48" || m.log.Selecting() || m.notice != "3 lines copied" {
		t.Fatalf("got visual %v, notice %q", m.log.Selecting(), m.notice)
	}
}

func Test_given_a_selection_when_a_line_arrives_then_the_selection_keeps_its_lines(t *testing.T) {
	m := press(focusedLog(50), "V", "k")

	m = m.addLog(logpane.Note("newest"))

	_, cmd := pressCmd(m, "y")
	if cmd == nil || fmt.Sprint(cmd()) != "line 48\nline 49" {
		t.Fatal("selection moved")
	}
}

func Test_given_a_selection_when_the_filter_changes_then_it_ends_and_the_cursor_returns_to_the_newest_line(t *testing.T) {
	m := press(focusedLog(50), "V", "k")

	m = press(m, "/", "l", "enter")

	if m.log.Selecting() || m.log.Cursor() != 0 {
		t.Fatalf("got visual %v, cursor %d", m.log.Selecting(), m.log.Cursor())
	}
}

func Test_given_a_copy_when_rendered_then_the_bar_says_how_many_lines(t *testing.T) {
	m := press(focusedLog(50), "V", "k", "y")

	lines := screen(m, 80, 24)

	if !strings.Contains(lines[len(lines)-1], "✔ 2 lines copied") {
		t.Fatalf("got %q", lines[len(lines)-1])
	}
}
