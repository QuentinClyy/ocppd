package form

import (
	"errors"
	"slices"
	"strings"
	"unicode"

	"charm.land/bubbles/v2/key"
	tea "charm.land/bubbletea/v2"
	"charm.land/huh/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
	"github.com/charmbracelet/x/ansi"
)

const listChrome = 7

type listed struct {
	ID       string `json:"id"`
	Password string `json:"password,omitempty"`
}

func parseListed(line string) listed {
	line = strings.TrimSpace(line)
	end := strings.IndexFunc(line, unicode.IsSpace)
	if end < 0 {
		return listed{ID: line}
	}
	return listed{ID: line[:end], Password: strings.TrimSpace(line[end:])}
}

type stationList struct {
	*huh.Input
	stations *[]listed
	draft    string
	width    int
	height   int
}

func newStationList(stations *[]listed) *stationList {
	l := &stationList{stations: stations}
	l.Input = huh.NewInput().Value(&l.draft).Validate(l.check)
	return l
}

func (l *stationList) check(line string) error {
	added := parseListed(line)
	if added.ID == "" && len(*l.stations) == 0 {
		return errors.New("add at least one station id")
	}
	if slices.ContainsFunc(*l.stations, func(s listed) bool { return s.ID == added.ID }) {
		return errors.New(added.ID + " is already in the list")
	}
	return nil
}

func (l *stationList) isBlank() bool {
	return strings.TrimSpace(l.draft) == ""
}

func (l *stationList) write(draft string) {
	l.draft = draft
	l.Input.Value(&l.draft)
}

func (l *stationList) add() {
	*l.stations = append(*l.stations, parseListed(l.draft))
	l.write("")
}

func (l *stationList) Update(msg tea.Msg) (huh.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.KeyPressMsg:
		switch key := msg.String(); {
		case key == "enter" && !l.isBlank() && l.check(l.draft) == nil:
			l.add()
			return l, nil
		case key == "backspace" && l.draft == "":
			l.takeBack()
			return l, nil
		}
	case tea.PasteMsg:
		if strings.ContainsAny(msg.Content, "\r\n") {
			l.paste(l.draft + msg.Content)
			return l, nil
		}
	}
	_, cmd := l.Input.Update(msg)
	return l, cmd
}

func (l *stationList) takeBack() {
	last := len(*l.stations) - 1
	if last < 0 {
		return
	}
	s := (*l.stations)[last]
	*l.stations = (*l.stations)[:last]
	l.write(strings.TrimSpace(s.ID + " " + s.Password))
}

func (l *stationList) paste(text string) {
	refused := ""
	for line := range strings.FieldsFuncSeq(text, func(r rune) bool { return r == '\r' || r == '\n' }) {
		l.write(line)
		switch {
		case l.isBlank():
		case l.check(line) == nil:
			l.add()
		case refused == "":
			refused = strings.TrimSpace(line)
		}
	}
	l.write(refused)
}

func (l *stationList) Blur() tea.Cmd {
	cmd := l.Input.Blur()
	if !l.isBlank() && l.Error() == nil {
		l.add()
	}
	return cmd
}

func (l *stationList) Zoom() bool {
	return true
}

func (l *stationList) WithHeight(height int) huh.Field {
	l.height = height
	return l
}

func (l *stationList) WithWidth(width int) huh.Field {
	l.width = width
	l.Input.WithWidth(max(width, 10))
	return l
}

func (l *stationList) KeyBinds() []key.Binding {
	return nil
}

func (l *stationList) View() string {
	widest := 0
	for _, s := range *l.stations {
		widest = max(widest, ansi.StringWidth(s.ID))
	}
	rows := max(l.height-listChrome, 0)
	var lines []string
	for _, s := range draw.Window(*l.stations, max(len(*l.stations)-rows, 0), rows) {
		row := "     " + draw.Pad(s.ID, widest) + "   " + draw.Dim.Render(s.Password)
		lines = append(lines, ansi.Truncate(row, l.width, "…"))
	}
	lines = append(lines, l.Input.View(), "", "   "+draw.Dim.Render(draw.Plural(len(*l.stations), "station")))
	return strings.Join(lines, "\n")
}
