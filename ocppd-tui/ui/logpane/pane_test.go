package logpane

import (
	"strconv"
	"testing"
)

func Test_given_a_full_log_when_a_line_is_appended_then_the_oldest_is_dropped(t *testing.T) {
	var p Pane
	for n := range Limit {
		p = p.Add(Note(strconv.Itoa(n)), Filter{})
	}

	lines := p.Add(Note("newest"), Filter{}).Lines()

	if len(lines) != Limit || lines[0].Text != "1" || lines[Limit-1].Text != "newest" {
		t.Fatalf("got %d lines from %q to %q", len(lines), lines[0].Text, lines[len(lines)-1].Text)
	}
}
