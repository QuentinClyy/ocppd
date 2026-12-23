package drag

import (
	"strings"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/charmbracelet/x/ansi"
)

type Point struct{ X, Y int }

type Rect struct{ X, Y, Width, Height int }

type Selection struct {
	Bounds   Rect
	From, To Point
	Live     bool
}

func Start(bounds Rect, at Point) Selection {
	return Selection{Bounds: bounds, From: at, To: at, Live: true}
}

func (s Selection) Extend(x, y int) Selection {
	s.To = Point{
		X: min(max(x, s.Bounds.X), s.Bounds.X+s.Bounds.Width-1),
		Y: min(max(y, s.Bounds.Y), s.Bounds.Y+s.Bounds.Height-1),
	}
	return s
}

func (s Selection) Moved() bool {
	return s.From != s.To
}

func (s Selection) Span() (start, end Point) {
	if s.To.Y < s.From.Y || (s.To.Y == s.From.Y && s.To.X < s.From.X) {
		return s.To, s.From
	}
	return s.From, s.To
}

func (s Selection) columns(y int) (left, right int) {
	start, end := s.Span()
	left, right = s.Bounds.X, s.Bounds.X+s.Bounds.Width
	if y == start.Y {
		left = start.X
	}
	if y == end.Y {
		right = end.X + 1
	}
	return left, right
}

func (s Selection) Text(lines []string) string {
	start, end := s.Span()
	var picked []string
	for y := start.Y; y <= end.Y && y < len(lines); y++ {
		left, right := s.columns(y)
		picked = append(picked, strings.TrimRight(ansi.Strip(ansi.Cut(lines[y], left, right)), " "))
	}
	return strings.TrimRight(strings.Join(picked, "\n"), "\n")
}

func (s Selection) Highlight(lines []string) []string {
	if !s.Live {
		return lines
	}
	shown := append([]string(nil), lines...)
	start, end := s.Span()
	for y := start.Y; y <= end.Y && y < len(shown); y++ {
		left, right := s.columns(y)
		line := shown[y]
		shown[y] = ansi.Cut(line, 0, left) +
			draw.Tint.Render(ansi.Strip(ansi.Cut(line, left, right))) +
			ansi.Cut(line, right, ansi.StringWidth(line))
	}
	return shown
}
