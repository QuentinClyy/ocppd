package ui

import (
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/drag"
)

const wheelStep = 3

func (m Model) wheel(msg tea.MouseWheelMsg) Model {
	var older int
	switch msg.Button {
	case tea.MouseWheelUp:
		older = wheelStep
	case tea.MouseWheelDown:
		older = -wheelStep
	default:
		return m
	}
	a, ok := m.layout().at(msg.X, msg.Y)
	switch {
	case !ok:
		return m
	case a.pane == logPane:
		m.log = m.log.Scroll(older, m.logFilter(), m.paneRows(logPane))
		return m
	}
	return m.scrollFleet(-older)
}

func (m Model) press(msg tea.MouseClickMsg) Model {
	if msg.Button != tea.MouseLeft {
		return m
	}
	m.notice = ""
	at := drag.Point{X: msg.X, Y: msg.Y}
	l := m.layout()
	switch a, ok := l.at(msg.X, msg.Y); {
	case m.overlaid():
		m.sel = drag.Start(drag.Rect{Width: m.width, Height: m.height}, at)
	case l.onDivider(msg.X, msg.Y):
		m.dragging = true
	case ok:
		m.sel = drag.Start(drag.Rect{X: a.x, Y: a.y, Width: a.width - 1, Height: a.height}, at)
	}
	return m
}

func (m Model) motion(msg tea.MouseMotionMsg) Model {
	switch {
	case m.dragging:
		return m.dragTo(msg.X, msg.Y)
	case m.sel.Live:
		m.sel = m.sel.Extend(msg.X, msg.Y)
	}
	return m
}

func (m Model) lift() (Model, tea.Cmd) {
	sel := m.sel
	m.dragging, m.sel = false, drag.Selection{}
	switch {
	case !sel.Live || (!sel.Moved() && m.overlaid()):
		return m, nil
	case !sel.Moved():
		m = m.click(sel.From)
		m.fleetScroll = m.fleetTop()
		return m, nil
	}
	start, end := sel.Span()
	text := sel.Text(frame(m))
	if text == "" {
		return m, nil
	}
	m.notice = copied(end.Y - start.Y + 1)
	return m, tea.SetClipboard(text)
}

func (m Model) click(at drag.Point) Model {
	l := m.layout()
	a, ok := l.at(at.X, at.Y)
	if !ok {
		return m
	}
	m.focus = a.pane
	index := at.Y - a.y - headRows(a.pane)
	if a.pane == fleetPane {
		return m.clickRow(index)
	}
	m.log = m.log.Click(index, m.logFilter(), m.paneRows(logPane))
	return m
}

func (m Model) clickRow(index int) Model {
	total := len(m.visibleRows())
	clicked := m.fleetTop() + index
	switch {
	case index < 0 || clicked >= total:
		return m
	case clicked == min(m.cursor, total-1):
		return m.move("enter")
	}
	m.cursor = clicked
	return m
}
