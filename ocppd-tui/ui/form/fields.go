package form

import (
	"errors"
	"strconv"
	"strings"

	"charm.land/huh/v2"
	"charm.land/lipgloss/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/draw"
)

const defaultsHint = "an empty field keeps the default, shown in grey\n"

func keyMap() *huh.KeyMap {
	keys := huh.NewDefaultKeyMap()
	keys.Confirm.Accept.SetEnabled(false)
	keys.Confirm.Reject.SetEnabled(false)
	keys.Select.Filter.SetEnabled(false)
	return keys
}

func yesNoKeyMap(yes ...string) *huh.KeyMap {
	keys := keyMap()
	keys.Confirm.Accept.SetKeys(append([]string{"y"}, yes...)...)
	keys.Confirm.Accept.SetEnabled(true)
	keys.Confirm.Reject.SetEnabled(true)
	return keys
}

func number(label, hint string, value *string) *textField {
	return input(label, hint, value).validated(func(text string) error {
		if _, err := strconv.ParseFloat(or(text, "0"), 64); err != nil {
			return errors.New(label + " must be a number")
		}
		return nil
	})
}

func whole(label, hint string, value *string) *textField {
	return input(label, hint, value).validated(func(text string) error {
		if count, err := strconv.Atoi(or(text, "1")); err != nil || count < 1 {
			return errors.New(label + " must be a whole number from 1")
		}
		return nil
	})
}

func choice(label, first, second string, isFirst *bool) *huh.Confirm {
	return huh.NewConfirm().Title(draw.Pad(label, labelWidth)).Affirmative(first).Negative(second).Value(isFirst).
		Inline(true).WithButtonAlignment(lipgloss.Left)
}

func or(text, fallback string) string {
	if trimmed := strings.TrimSpace(text); trimmed != "" {
		return trimmed
	}
	return fallback
}
