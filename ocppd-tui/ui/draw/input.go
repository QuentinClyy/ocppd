package draw

import "charm.land/bubbles/v2/textinput"

func NewInput(value string) textinput.Model {
	input := textinput.New()
	input.Prompt = "> "
	styles := input.Styles()
	styles.Focused.Prompt = Accent
	styles.Focused.Text = Plain
	styles.Cursor.Color = nil
	styles.Cursor.Blink = false
	input.SetStyles(styles)
	input.SetValue(value)
	input.Focus()
	return input
}
