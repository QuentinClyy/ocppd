package motion

import "testing"

func Test_given_a_list_when_a_motion_key_is_pressed_then_the_index_moves_within_it(t *testing.T) {
	moves := []struct {
		key         string
		index, want int
	}{
		{"j", 3, 4}, {"down", 3, 4}, {"j", 9, 9},
		{"k", 3, 2}, {"up", 3, 2}, {"k", 0, 0},
		{"ctrl+d", 1, 4}, {"ctrl+d", 8, 9},
		{"ctrl+u", 5, 2}, {"ctrl+u", 1, 0},
		{"g", 5, 0}, {"G", 5, 9},
	}
	for _, m := range moves {
		if got, ok := Move(m.key, m.index, 9, 6); !ok || got != m.want {
			t.Fatalf("%s from %d: got %d %v, want %d", m.key, m.index, got, ok, m.want)
		}
	}
}

func Test_given_an_empty_list_when_moved_then_the_index_is_0(t *testing.T) {
	if got, _ := Move("G", 0, -1, 6); got != 0 {
		t.Fatalf("got %d", got)
	}
}

func Test_given_another_key_when_moved_then_the_index_stays(t *testing.T) {
	if got, ok := Move("p", 3, 9, 6); ok || got != 3 {
		t.Fatalf("got %d %v", got, ok)
	}
}
