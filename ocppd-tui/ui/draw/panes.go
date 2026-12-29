package draw

const (
	WideWidth   = 150
	MinPaneRows = 3
)

func IsWide(width int) bool {
	return width >= WideWidth
}

func Besides(left, right []string) []string {
	lines := make([]string, len(left))
	for index := range left {
		lines[index] = left[index] + right[index]
	}
	return lines
}
