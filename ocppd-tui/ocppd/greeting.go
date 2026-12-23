package ocppd

import "encoding/json"

type Greeting struct {
	Kind    string
	Csms    string
	Wss     string
	Version string
}

func ParseGreeting(line string) (Greeting, bool) {
	var parsed Greeting
	if json.Unmarshal([]byte(line), &parsed) != nil || parsed.Kind != "daemon" {
		return Greeting{}, false
	}
	return parsed, true
}
