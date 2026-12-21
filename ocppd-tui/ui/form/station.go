package form

import (
	"charm.land/huh/v2"
	"github.com/QuentinClyy/ocppd/ocppd-tui/ui/command"
)

func BackupPower(station string) *Form {
	hasBackup := true
	page := newStep("", choice("", "yes", "no", &hasBackup).Inline(false).
		Title("Does the station have backup power?").
		Description("yes: a power cut stops and reports its transactions first\n"+
			"no:  it goes down at once and reports PowerLoss after it boots\n\n"+
			"yes is the default, the station doesn't tell which one is set"))
	f := &Form{
		title:    "backup power",
		subject:  station,
		steps:    []step{page},
		isNested: true,
		line:     func() string { return command.BackupPower(station, hasBackup) },
	}
	return f.build(yesNoKeyMap())
}

func FailTransfer(station string) *Form {
	var stage string
	page := newStep("", huh.NewSelect[string]().
		Title("Which stage should fail next?").
		Description("once, then transfers work again").
		Options(
			huh.NewOption("download   of a firmware update", "download"),
			huh.NewOption("signature  of a firmware update", "signature"),
			huh.NewOption("install    of a firmware update", "install"),
			huh.NewOption("upload     of diagnostics or a log", "upload"),
		).Value(&stage))
	f := &Form{
		title:    "fail a transfer",
		subject:  station,
		steps:    []step{page},
		isNested: true,
		line:     func() string { return command.FailTransfer(station, stage) },
	}
	return f.build(keyMap())
}
