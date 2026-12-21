package draw

import (
	"strconv"
	"strings"

	"github.com/charmbracelet/x/ansi"
)

func Pad(text string, width int) string {
	return text + strings.Repeat(" ", max(width-ansi.StringWidth(text), 0))
}

func PadLeft(text string, width int) string {
	return strings.Repeat(" ", max(width-ansi.StringWidth(text), 0)) + text
}

func Fit(text string, width int) string {
	return Pad(ansi.Truncate(text, width, "…"), width)
}

func Split(left, right string, width int) string {
	return Pad(ansi.Truncate(left, max(width-ansi.StringWidth(right)-1, 0), "…"), width-ansi.StringWidth(right)) + right
}

func Dash(text string) string {
	if text == "" {
		return "—"
	}
	return text
}

func Tail(text string, width int) string {
	runes := []rune(text)
	return string(runes[max(len(runes)-width, 0):])
}

func Plural(count int, noun string) string {
	if count == 1 {
		return "1 " + noun
	}
	return strconv.Itoa(count) + " " + noun + "s"
}
