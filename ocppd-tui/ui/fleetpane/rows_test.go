package fleetpane

import (
	"testing"

	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
)

func twoStations() fleet.Fleet {
	var f fleet.Fleet
	for _, line := range []string{
		`{"station":"CP1","at":1,"kind":"status_changed","connector":1,"status":"Available"}`,
		`{"station":"CP1","at":1,"kind":"status_changed","connector":2,"status":"Available"}`,
		`{"station":"CP2","at":1,"kind":"status_changed","connector":1,"status":"Available"}`,
	} {
		f.Apply(line)
	}
	return f
}

func Test_given_new_stations_when_listed_then_one_collapsed_row_each(t *testing.T) {
	f := twoStations()

	visible := New().Rows(Shown{Fleet: f})

	if len(visible) != 2 || visible[0] != (Row{0, StationRow}) || visible[1] != (Row{1, StationRow}) {
		t.Fatalf("got %v", visible)
	}
}

func Test_given_expanded_stations_when_listed_then_their_connectors_follow_them(t *testing.T) {
	f := twoStations()

	visible := New().Expand("CP1").Expand("CP2").Rows(Shown{Fleet: f})

	want := []Row{{0, StationRow}, {0, 0}, {0, 1}, {1, StationRow}, {1, 0}}
	if len(visible) != len(want) {
		t.Fatalf("got %v", visible)
	}
	for index := range want {
		if visible[index] != want[index] {
			t.Fatalf("got %v", visible)
		}
	}
}
