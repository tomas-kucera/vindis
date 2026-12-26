package vindis

import (
	"slices"
	"strings"
)

const (
	keptHeader = "Vindis kept 1"
	// The line after which the kept list follows, as it was fetched.
	keptList = "list:"
)

type seen struct {
	number uint64
	day    Day
}

// Kept is what an app saves between starts, beside the pasted key: written with String, read with
// ReadKept. It holds nothing secret. The zero value is that of a first start.
type Kept struct {
	latest Day    // the latest day seen, so that a clock set back does not help
	listed []seen // licences found on a list, and the day each first was
	list   string // the last list taken; empty for none
}

// Checked is a licence the app accepts.
type Checked struct {
	Licence Licence
	// Today is the day to judge it by, such as with Licence.Opens: never before one seen earlier.
	Today Day
	// Stops is the day a revoked licence stops, which the app says; 0 if it is not revoked.
	Stops Day
}

// ReadKept reads what String wrote. Anything else gives that of a first start.
func ReadKept(text string) Kept {
	var kept Kept
	line, rest, _ := strings.Cut(text, "\n")
	if strings.TrimRight(line, "\r ") != keptHeader {
		return kept
	}
	for rest != "" {
		line, rest, _ = strings.Cut(rest, "\n")
		line = strings.TrimRight(line, "\r ")
		if line == keptList {
			kept.list = rest
			break
		}
		if written, ok := strings.CutPrefix(line, "latest: "); ok {
			kept.latest, _ = ParseDay(written)
		} else if written, ok := strings.CutPrefix(line, "listed: "); ok {
			name, date, _ := strings.Cut(written, " ")
			number, numbered := NumberOf(name)
			day, dated := ParseDay(date)
			if numbered && dated {
				kept.listed = append(kept.listed, seen{number, day})
			}
		}
	}
	return kept
}

// String is the text to save.
func (k Kept) String() string {
	var out strings.Builder
	out.WriteString(keptHeader + "\n")
	if k.latest != 0 {
		out.WriteString("latest: " + k.latest.String() + "\n")
	}
	for _, s := range k.listed {
		out.WriteString("listed: " + NameOf(s.number) + " " + s.day.String() + "\n")
	}
	if k.list != "" {
		out.WriteString(keptList + "\n" + k.list)
	}
	return out.String()
}

// TakeList keeps a fetched list of revoked licences if it is genuine and not older than the one
// kept, and tells whether it was taken. If fetching fails, call nothing: the app carries on.
func (p Product) TakeList(kept *Kept, fetched string, listKeys map[uint8]PublicKey) (bool, error) {
	list, err := p.ReadList(fetched, listKeys)
	if err != nil {
		return false, err
	}
	if old, err := p.ReadList(kept.list, listKeys); err == nil && list.Number < old.Number {
		return false, nil
	}
	kept.list = fetched
	return true, nil
}

// Check is what an app asks at each start, and after taking a list: is this key good now? Pass
// Today(), and save kept afterwards, also after an error.
//
// A revoked licence is accepted for WarningDays from the day it is first found on a list, with
// Stops set, and after that is ErrRefused.
func (p Product) Check(kept *Kept, pasted string, listKeys map[uint8]PublicKey, today Day) (Checked, error) {
	today = max(today, kept.latest)
	kept.latest = today
	licence, err := p.Read(pasted)
	if err != nil {
		return Checked{}, err
	}
	checked := Checked{Licence: licence, Today: today}
	list, err := p.ReadList(kept.list, listKeys)
	if err != nil {
		return checked, nil
	}
	// Forgotten only once a list no longer holds it, so that another key pasted in between does
	// not start the warning anew.
	kept.listed = slices.DeleteFunc(kept.listed, func(s seen) bool { return !list.Holds(s.number) })
	if !list.Holds(licence.Number) {
		return checked, nil
	}
	first := today
	if at := slices.IndexFunc(kept.listed, func(s seen) bool { return s.number == licence.Number }); at >= 0 {
		first = kept.listed[at].day
	} else {
		kept.listed = append(kept.listed, seen{licence.Number, today})
	}
	stops, refused := Standing(first, today)
	if refused {
		return Checked{}, ErrRefused
	}
	checked.Stops = stops
	return checked, nil
}
