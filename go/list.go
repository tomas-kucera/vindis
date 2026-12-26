package vindis

import (
	"encoding/hex"
	"errors"
	"slices"
	"strconv"
	"strings"
)

const (
	// The first line, without its format number.
	listHeader = "Vindis refused "
	// WarningDays is how long an app warns before a refused licence stops.
	WarningDays = 14
)

var (
	// ErrNotAList means this is not a refused list at all.
	ErrNotAList = errors.New("This is not a list of revoked licences.")
	// ErrListWrong means the list was changed, cut off, or not signed for this product.
	ErrListWrong = errors.New("The list of revoked licences is not right.")
	// ErrListNewer means the list was made for a newer version of the app.
	ErrListNewer = errors.New("The list of revoked licences needs a newer version.")
)

// RefusedList is the signed list of refused licences, which an app fetches.
type RefusedList struct {
	// Number rises with every list. An app never takes a lower one than it has.
	Number  uint64
	Issued  Day
	Refused []uint64
}

// Holds tells whether a licence is on the list.
func (l RefusedList) Holds(licence uint64) bool { return slices.Contains(l.Refused, licence) }

// Standing tells what has become of a licence that is on the list. firstSeen is the day the app
// first found its licence on a list, which the app keeps. Until stops the licence still works, and
// the app says that it stops on that day.
func Standing(firstSeen, today Day) (stops Day, refused bool) {
	stops = firstSeen.After(WarningDays)
	return stops, today >= stops
}

// A number as the other libraries read it, which may start with a plus.
func number(text string, bits int) (uint64, bool) {
	n, err := strconv.ParseUint(strings.TrimPrefix(text, "+"), 10, bits)
	return n, err == nil
}

// Lines end with a line feed, with or without a carriage return before it.
func lines(text string) []string {
	all := strings.Split(text, "\n")
	for i := range all[:len(all)-1] {
		all[i] = strings.TrimSuffix(all[i], "\r")
	}
	if all[len(all)-1] == "" {
		all = all[:len(all)-1]
	}
	return all
}

// ReadList reads a list with the public keys for lists, which are not those for licences.
// The error is one of ErrNotAList, ErrListWrong and ErrListNewer.
func (p Product) ReadList(text string, keys map[uint8]PublicKey) (RefusedList, error) {
	var none RefusedList
	all := lines(text)
	if len(all) == 0 {
		return none, ErrNotAList
	}
	format, ok := strings.CutPrefix(all[0], listHeader)
	if !ok {
		return none, ErrNotAList
	}
	if n, ok := number(format, 32); !ok || n == 0 {
		return none, ErrListWrong
	} else if n > 1 {
		return none, ErrListNewer
	}
	// Line ends may have been changed on the way; the signature is over plain ones.
	last, all := all[len(all)-1], all[:len(all)-1]
	written, ok := strings.CutPrefix(last, "signature: ")
	signature, err := hex.DecodeString(written)
	if !ok || err != nil || len(signature) != signatureSize || len(all) < 4 {
		return none, ErrListWrong
	}
	field := func(line, name string, bits int) (uint64, bool) {
		value, ok := strings.CutPrefix(line, name)
		n, good := number(value, bits)
		return n, ok && good
	}
	keyNumber, ok := field(all[1], "key: ", 8)
	if !ok {
		return none, ErrListWrong
	}
	key, ok := keys[uint8(keyNumber)]
	if !ok {
		return none, ErrListNewer
	}
	body := strings.Join(all, "\n") + "\n"
	if !verify(key, purposed("Vindis refused 1", p.ID, []byte(body)), signature) {
		return none, ErrListWrong
	}
	list, ok := field(all[2], "list: ", 64)
	written, named := strings.CutPrefix(all[3], "day: ")
	issued, good := ParseDay(written)
	if !ok || !named || !good {
		return none, ErrListWrong
	}
	result := RefusedList{Number: list, Issued: issued}
	for _, line := range all[4:] {
		licence, ok := NumberOf(line)
		if !ok {
			return none, ErrListWrong
		}
		result.Refused = append(result.Refused, licence)
	}
	return result, nil
}
