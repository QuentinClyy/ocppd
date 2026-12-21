package draw

import (
	"image/color"

	"charm.land/lipgloss/v2"
)

var (
	Plain  = lipgloss.NewStyle()
	Bold   = lipgloss.NewStyle().Bold(true)
	Accent = lipgloss.NewStyle().Foreground(lipgloss.Cyan)
	Good   = lipgloss.NewStyle().Foreground(lipgloss.Green)
	Warn   = lipgloss.NewStyle().Foreground(lipgloss.Yellow)
	Bad    = lipgloss.NewStyle().Foreground(lipgloss.Red)
	Tag    = Accent.Reverse(true)

	Dim  = lipgloss.NewStyle().Faint(true)
	Tint = lipgloss.NewStyle().Reverse(true)
)

func Adapt(foreground, background color.Color) {
	shades := lipgloss.Blend1D(9, background, foreground)
	Tint = lipgloss.NewStyle().Background(shades[1])
	Dim = lipgloss.NewStyle().Foreground(shades[5])
}

func StatusStyle(status string) lipgloss.Style {
	switch status {
	case "Charging", "up", "Accepted":
		return Good
	case "Faulted", "Rejected", "down":
		return Bad
	case "Unavailable", "Pending":
		return Warn
	case "Reserved":
		return Accent
	case "off":
		return Dim
	}
	return Plain
}
