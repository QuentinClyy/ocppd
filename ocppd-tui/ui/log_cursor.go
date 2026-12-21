package ui

import (
	"strings"

	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

func (m Model) clampLog(offset int) int {
	return min(max(offset, 0), max(len(m.shownLog())-m.paneRows(logPane), 0))
}

func (m Model) moveLog(cursor int) Model {
	m.logCursor = min(max(cursor, 0), max(len(m.shownLog())-1, 0))
	offset := min(m.clampLog(m.logOffset), m.logCursor)
	m.logOffset = m.clampLog(max(offset, m.logCursor-m.paneRows(logPane)+1))
	return m
}

func (m Model) scrollLog(lines int) Model {
	m.logOffset = m.clampLog(m.clampLog(m.logOffset) + lines)
	bottom := m.logOffset + max(m.paneRows(logPane), 1) - 1
	m.logCursor = min(max(m.logCursor, m.logOffset), bottom, max(len(m.shownLog())-1, 0))
	return m
}

func (m Model) resetLog() Model {
	m.logCursor, m.logOffset, m.isSelecting = 0, 0, false
	return m
}

func (m Model) selection() (int, int) {
	if !m.isSelecting {
		return m.logCursor, m.logCursor
	}
	return min(m.logAnchor, m.logCursor), max(m.logAnchor, m.logCursor)
}

func copied(lines int) string {
	return draw.Plural(lines, "line") + " copied"
}

func (m Model) copyLines(newest, oldest int) (Model, tea.Cmd) {
	log := m.shownLog()
	oldest = min(oldest, len(log)-1)
	if newest > oldest {
		return m, nil
	}
	var lines []string
	for _, e := range log[len(log)-1-oldest : len(log)-newest] {
		lines = append(lines, e.line())
	}
	m.isSelecting, m.notice = false, copied(len(lines))
	return m, tea.SetClipboard(strings.Join(lines, "\n"))
}
