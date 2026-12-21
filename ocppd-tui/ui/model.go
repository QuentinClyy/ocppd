package ui

import (
	"image/color"
	"time"

	"charm.land/bubbles/v2/textinput"
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ocppd"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/actions"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/form"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/station"
)

type Model struct {
	csms        string
	expected    string
	daemon      string
	send        func(string) error
	zone        *time.Location
	log         []entry
	fleet       fleet.Fleet
	expanded    map[string]bool
	cursor      int
	fleetScroll int
	byStation   bool
	logOffset   int
	logCursor   int
	logAnchor   int
	isSelecting bool
	notice      string
	help        bool
	helpTop     int
	focus       pane
	filters     [paneCount]textinput.Model
	filtering   bool
	zoomed      bool
	dragging    bool
	sel         selection
	sideWidth   int
	bottomRows  int
	form        *form.Form
	accept      func(Model) Model
	details     *station.Screen
	actions     *actions.Menu
	stopping    bool
	lost        bool
	width       int
	height      int
	foreground  color.Color
	background  color.Color
}

func New(send func(string) error) Model {
	return Model{send: send, zone: time.Local, expanded: map[string]bool{}, filters: [paneCount]textinput.Model{newFilter(), newFilter()}}
}

func (m Model) Expecting(version string) Model {
	m.expected = version
	return m
}

func (m Model) Lost() bool {
	return m.lost
}

func (m Model) Init() tea.Cmd {
	return tea.Batch(tea.RequestForegroundColor, tea.RequestBackgroundColor)
}

func (m Model) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.WindowSizeMsg:
		m.width, m.height = msg.Width, msg.Height
		if m.form != nil {
			return m, m.form.Resize(m.formSize())
		}
	case tea.ForegroundColorMsg:
		m.foreground = msg.Color
		m.adapt()
	case tea.BackgroundColorMsg:
		m.background = msg.Color
		m.adapt()
	case tea.KeyPressMsg:
		m, cmd := m.key(msg)
		m.fleetScroll = m.fleetTop()
		return m, cmd
	case tea.MouseWheelMsg:
		if !m.overlaid() {
			m = m.wheel(msg)
		}
	case tea.MouseClickMsg:
		m = m.press(msg)
	case tea.MouseMotionMsg:
		m = m.motion(msg)
	case tea.MouseReleaseMsg:
		return m.lift()
	case ocppd.EventMsg:
		if g, ok := parseGreeting(string(msg)); ok {
			m.csms, m.daemon = g.Csms, g.Version
			return m, nil
		}
		m = m.observe(string(msg))
		if station.IsDescription(string(msg)) {
			return m, nil
		}
		m.fleet.Apply(string(msg))
		m = m.addLog(logEntry(string(msg), m.zone))
	case ocppd.ClosedMsg:
		m.lost = !m.stopping
		return m, tea.Quit
	default:
		m, cmd, _ := m.typeIn(msg)
		return m, cmd
	}
	return m, nil
}

func (m Model) adapt() {
	if m.foreground != nil && m.background != nil {
		draw.Adapt(m.foreground, m.background)
	}
}

func (m Model) sendLine(line string) Model {
	if err := m.send(line); err != nil {
		m.notice = ""
		m = m.addLog(entry{text: "send: " + err.Error()})
	}
	return m
}

func (m Model) View() tea.View {
	view := tea.NewView(render(m))
	view.AltScreen = true
	view.MouseMode = tea.MouseModeCellMotion
	return view
}

func (m Model) overlaid() bool {
	return m.help || m.form != nil || m.details != nil || m.actions != nil
}

func (m Model) outdated() bool {
	return m.expected != "" && m.daemon != "" && m.daemon != m.expected
}
