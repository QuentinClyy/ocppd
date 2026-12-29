package actions

import (
	"github.com/QuentinClyy/ocppd/ocppd-tui/fleet"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/form"
)

type Action struct {
	Name    string
	At      command.Target
	Line    string
	Ask     func(station string) *form.Form
	key     string
	effect  string
	blocked string
}

func onConnector(at command.Target) []Action {
	list := []Action{
		{key: "f", Name: "fault", effect: "its transaction stops, new ones are refused", Line: command.Fault(at)},
		{key: "c", Name: "clear fault", effect: "also repairs a broken lock", Line: command.ClearFault(at)},
		{key: "l", Name: "break the lock", effect: "unlocking fails and plugging in faults it", Line: command.BreakLock(at)},
		{key: "U", Name: "unplug from the car", effect: "a socket cable stays in the station", Line: command.UnplugEV(at)},
		{key: "e", Name: "EV stops drawing", effect: "the transaction stays open", Line: command.SuspendEV(at)},
		{key: "r", Name: "EV resumes drawing", effect: "after it stopped", Line: command.ResumeEV(at)},
	}
	for index := range list {
		list[index].At = at
		if at.Connector == 0 {
			list[index].blocked = "open the station and pick a connector"
		}
	}
	return list
}

func onStation(s fleet.Station) []Action {
	itself := command.Target{Station: s.ID}
	link := Action{key: "o", Name: "take offline", effect: "transactions go on, their messages wait"}
	if s.Held {
		link.Name, link.effect = "bring online", "it connects and sends the messages that waited"
	}
	link.Line = command.Link(s.ID, s.Held)
	v16Only := ""
	if s.Ocpp == "2.0.1" {
		v16Only = "1.6 stations only"
	}
	list := []Action{
		link,
		{key: "x", Name: "power cut", effect: "it goes down, then boots again", Line: command.PowerCut(s.ID)},
		{key: "b", Name: "backup power", effect: "what a power cut does to its transactions", Ask: form.BackupPower, blocked: v16Only},
		{key: "t", Name: "fail a transfer", effect: "the next download, install or upload", Ask: form.FailTransfer},
		{key: "F", Name: "fault station", effect: "connector 0 reports Faulted, no other does", Line: command.Fault(itself), blocked: v16Only},
		{key: "C", Name: "clear station fault", effect: "connector 0 is available again", Line: command.ClearFault(itself), blocked: v16Only},
	}
	for index := range list {
		list[index].At = itself
	}
	return list
}
