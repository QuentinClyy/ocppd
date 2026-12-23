package ui

import (
	"strings"

	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/motion"
	"github.com/charmbracelet/x/ansi"
)

const readingHead = 2

func (m Model) openLine() Model {
	if l, ok := m.log.Current(m.logFilter()); ok {
		m.reading, m.readingTop = &l, 0
	}
	return m
}

func (m Model) readingLines() []string {
	return strings.Split(ansi.Hardwrap(m.reading.Document(), max(m.width-2, 1), true), "\n")
}

func (m Model) readingScreen(rows int) []string {
	header := []string{" " + draw.Tag.Render(" line ") + "  " +
		draw.Dim.Render(strings.TrimSpace(m.reading.Clock+"  "+m.reading.Station+"  "+m.reading.Kind)), ""}
	all := m.readingLines()
	content := make([]string, max(rows-readingHead, 0))
	for index, line := range draw.Window(all, m.readingTop, len(content)) {
		content[index] = " " + line
	}
	return append(header, draw.Scrollbar(content, m.width, len(all), m.readingTop, " ")...)
}

func (m Model) readingRows() int {
	return max(m.height-footerRows-readingHead, 0)
}

func (m Model) scrollReading(lines int) Model {
	last := max(len(m.readingLines())-m.readingRows(), 0)
	m.readingTop = min(max(m.readingTop+lines, 0), last)
	return m
}

func (m Model) readingKey(key string) Model {
	rows := m.readingRows()
	if top, ok := motion.Move(key, m.readingTop, len(m.readingLines())-rows, rows); ok {
		m.readingTop = top
		return m
	}
	switch key {
	case "esc", "enter", "q":
		m.reading = nil
	}
	return m
}
