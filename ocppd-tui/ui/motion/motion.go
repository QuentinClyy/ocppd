package motion

func Move(key string, index, last, page int) (int, bool) {
	switch key {
	case "j", "down":
		index++
	case "k", "up":
		index--
	case "ctrl+d":
		index += max(page/2, 1)
	case "ctrl+u":
		index -= max(page/2, 1)
	case "g":
		index = 0
	case "G":
		index = last
	default:
		return index, false
	}
	return max(min(index, last), 0), true
}
