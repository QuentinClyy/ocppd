package form

import (
	"strconv"
	"strings"
)

func fillText(fields map[string]any, key, text string) {
	if trimmed := strings.TrimSpace(text); trimmed != "" {
		fields[key] = trimmed
	}
}

func fillNumber(fields map[string]any, key, text string, scale float64) {
	if value, err := strconv.ParseFloat(strings.TrimSpace(text), 64); err == nil {
		fields[key] = value / scale
	}
}

func fillWhole(fields map[string]any, key, text string) {
	if value, err := strconv.Atoi(strings.TrimSpace(text)); err == nil {
		fields[key] = value
	}
}
