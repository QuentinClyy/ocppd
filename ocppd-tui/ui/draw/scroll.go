package draw

import "github.com/charmbracelet/x/ansi"

func Follow(top, cursor, rows, total int) int {
	top = min(max(top, 0), max(total-rows, 0))
	if cursor < top {
		top = cursor
	}
	if cursor >= top+rows {
		top = cursor - rows + 1
	}
	return max(top, 0)
}

func Window[T any](lines []T, top, height int) []T {
	top = min(top, len(lines))
	return lines[top:min(top+max(height, 0), len(lines))]
}

func Fill(lines []string, height int) []string {
	for len(lines) < height {
		lines = append(lines, "")
	}
	return lines
}

func Thumb(total, rows, top int) (int, int) {
	if total <= rows || rows == 0 {
		return 0, 0
	}
	size := max(rows*rows/total, 1)
	start := top * (rows - size) / (total - rows)
	return start, start + size
}

func Scrollbar(lines []string, width, total, top int, track string) []string {
	start, end := Thumb(total, len(lines), top)
	for index, line := range lines {
		mark := track
		if index >= start && index < end {
			mark = Dim.Render("▐")
		}
		lines[index] = Pad(ansi.Truncate(line, width-1, ""), width-1) + mark
	}
	return lines
}
