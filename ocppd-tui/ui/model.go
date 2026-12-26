package ui

import (
	"time"

	"charm.land/bubbles/v2/textinput"
	tea "charm.land/bubbletea/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ocppd"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/actions"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/drag"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/filter"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/fleetpane"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/form"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/logpane"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/station"
)

type Model struct {
	csms       string
	wss        string
	expected   string
	daemon     string
	send       func(string) error
	zone       *time.Location
	log        logpane.Pane
	wireLog    bool
	fleet      fleet.Fleet
	stations   fleetpane.Pane
	cursor     int
	notice     string
	help       bool
	helpTop    int
	reading    *logpane.Line
	readingTop int
	focus      pane
	filters    [paneCount]textinput.Model
	filtering  bool
	zoomed     bool
	dragging   bool
	sel        drag.Selection
	sideWidth  int
	bottomRows int
	form       *form.Form
	accept     func(Model) Model
	details    *station.Screen
	actions    *actions.Menu
	stopping   bool
	lost       bool
	width      int
	height     int
}

func New(send func(string) error) Model {
	return Model{send: send, zone: time.Local, stations: fleetpane.New(), filters: [paneCount]textinput.Model{filter.New(), filter.New()}}
}

func (m Model) Expecting(version string) Model {
	m.expected = version
	return m
}

func (m Model) Lost() bool {
	return m.lost
}

func (m Model) Init() tea.Cmd {
	return nil
}

func (m Model) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.WindowSizeMsg:
		m.width, m.height = msg.Width, msg.Height
		if m.form != nil {
			return m, m.form.Resize(m.formSize())
		}
	case tea.KeyPressMsg:
		m, cmd := m.key(msg)
		m.stations = m.stations.Follow(m.shown())
		return m, cmd
	case tea.MouseWheelMsg:
		if m.reading != nil || !m.overlaid() {
			m = m.wheel(msg)
		}
	case tea.MouseClickMsg:
		m = m.press(msg)
	case tea.MouseMotionMsg:
		m = m.motion(msg)
	case tea.MouseReleaseMsg:
		return m.lift()
	case ocppd.EventsMsg:
		var cmds []tea.Cmd
		for _, line := range msg {
			var cmd tea.Cmd
			m, cmd = m.event(line)
			cmds = append(cmds, cmd)
		}
		return m, tea.Batch(cmds...)
	case ocppd.ClosedMsg:
		m.lost = !m.stopping
		return m, tea.Quit
	default:
		m, cmd, _ := m.typeIn(msg)
		return m, cmd
	}
	return m, nil
}

func (m Model) event(line string) (Model, tea.Cmd) {
	if g, ok := ocppd.ParseGreeting(line); ok {
		return m.greet(g)
	}
	m = m.observe(line)
	if station.IsDescription(line) {
		return m, nil
	}
	m.fleet.Apply(line)
	return m.addLog(logpane.Parse(line, m.zone)), nil
}

func (m Model) sendLine(line string) Model {
	if err := m.send(line); err != nil {
		m.notice = ""
		m = m.addLog(logpane.Note("send: " + err.Error()))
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
	return m.help || m.reading != nil || m.form != nil || m.details != nil || m.actions != nil
}

func (m Model) outdated() bool {
	return m.expected != "" && m.daemon != "" && m.daemon != m.expected
}
