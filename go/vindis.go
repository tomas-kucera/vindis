// Package vindis reads licence keys an app checks offline. Nothing here needs the internet or the
// time. The format is in FORMAT.md.
package vindis

import (
	"encoding/binary"
	"errors"
	"slices"
	"strings"
	"unicode"
	"unicode/utf8"
)

const (
	format = 1
	// Bytes of the payload before the owner's name.
	head          = 18
	signatureSize = 64
	tagEnds       = 1
	tagFeature    = 2
	// Fields from this tag on may be skipped by a reader that does not know them.
	tagOptional = 128
)

const (
	// LongestOwner is the longest name of an owner, in bytes.
	LongestOwner = 120
	// LongestFeature is the longest name of a feature, in bytes.
	LongestFeature = 40
)

var (
	// ErrNotAKey means this is not a key of this product.
	ErrNotAKey = errors.New("This is not a licence key of this product.")
	// ErrNotWhole means the key is shorter than it says it is.
	ErrNotWhole = errors.New("A part of the key is missing. Copy all of it, up to its last line.")
	// ErrWrong means the key was changed, or not signed for this product.
	ErrWrong = errors.New("The key is not right: something in it was changed. Copy it again.")
	// ErrNewer means the key was made for a newer version of the app.
	ErrNewer = errors.New("This key needs a newer version.")
	// ErrRefused means the licence is on the list of revoked licences.
	ErrRefused = errors.New("This licence is no longer valid.")
)

// Product is what an app knows of itself.
type Product struct {
	// ID is signed with every key, such as "cursoris".
	ID string
	// Prefix is what its keys start with, capital letters and digits, such as "CURSORIS".
	Prefix string
	// Keys are the public keys it accepts, by number.
	Keys map[uint8]PublicKey
	// Refused are the licence numbers it no longer accepts.
	Refused []uint64
}

// Grant is a feature granted by name.
type Grant struct {
	Feature string
	// Ends is the last day it is granted; 0 for as long as the licence.
	Ends Day
}

// Licence is what a key says.
type Licence struct {
	// Kind means what the product says it does.
	Kind uint8
	// Number names the licence, such as in the list of refused ones. At most 48 bits.
	Number uint64
	Issued Day
	// UpdatesUntil covers features that came out up to this day; 0 for all.
	UpdatesUntil Day
	// Ends is the last day the licence is valid; 0 for good.
	Ends     Day
	People   uint16
	Owner    string
	Features []Grant
}

// Name is the licence number as people see it.
func (l Licence) Name() string { return NameOf(l.Number) }

// ValidOn tells whether the licence has not ended on this day.
func (l Licence) ValidOn(today Day) bool { return l.Ends == 0 || today <= l.Ends }

// Covers tells whether a feature that came out on released is covered by the date of updates.
func (l Licence) Covers(released Day) bool {
	return l.UpdatesUntil == 0 || released <= l.UpdatesUntil
}

// Grants tells whether a feature is granted by name on this day.
func (l Licence) Grants(feature string, today Day) bool {
	return slices.ContainsFunc(l.Features, func(g Grant) bool {
		return g.Feature == feature && (g.Ends == 0 || today <= g.Ends)
	})
}

// Opens is the usual rule: the licence is valid, and the feature is covered or granted.
func (l Licence) Opens(feature string, released, today Day) bool {
	return l.ValidOn(today) && (l.Covers(released) || l.Grants(feature, today))
}

// Read reads a key as it was pasted: spaces, line breaks and dashes do not matter, nor does case.
// The error is one of ErrNotAKey, ErrNotWhole, ErrWrong, ErrNewer and ErrRefused.
func (p Product) Read(text string) (Licence, error) {
	var letters strings.Builder
	for _, c := range []byte(text) {
		switch {
		case c >= 'a' && c <= 'z':
			letters.WriteByte(c - 'a' + 'A')
		case c >= 'A' && c <= 'Z', c >= '0' && c <= '9':
			letters.WriteByte(c)
		}
	}
	rest, ok := strings.CutPrefix(letters.String(), p.Prefix)
	if !ok {
		return Licence{}, ErrNotAKey
	}
	bytes, exact, ok := fromBase32(rest)
	switch {
	case !ok:
		return Licence{}, ErrWrong
	case len(bytes) == 0:
		return Licence{}, ErrNotWhole
	case bytes[0] > format:
		return Licence{}, ErrNewer
	case bytes[0] < format:
		return Licence{}, ErrWrong
	case len(bytes) < 3:
		return Licence{}, ErrNotWhole
	}
	length := int(binary.BigEndian.Uint16(bytes[1:3]))
	switch {
	case len(bytes) < length+signatureSize:
		return Licence{}, ErrNotWhole
	case len(bytes) > length+signatureSize, !exact, length < head:
		return Licence{}, ErrWrong
	}
	payload, signature := bytes[:length], bytes[length:]
	// A signing key made after this version came out is not known here.
	key, ok := p.Keys[payload[3]]
	if !ok {
		return Licence{}, ErrNewer
	}
	if !verify(key, purposed("Vindis licence 1", p.ID, payload), signature) {
		return Licence{}, ErrWrong
	}
	licence, err := parse(payload)
	if err != nil {
		return Licence{}, err
	}
	if slices.Contains(p.Refused, licence.Number) {
		return Licence{}, ErrRefused
	}
	return licence, nil
}

func featureName(name string) bool {
	if len(name) < 1 || len(name) > LongestFeature {
		return false
	}
	for _, b := range []byte(name) {
		if !(b >= 'a' && b <= 'z' || b >= '0' && b <= '9' || b == '.' || b == '_' || b == '-') {
			return false
		}
	}
	return true
}

func ownerName(name string) bool {
	return len(name) >= 1 && len(name) <= LongestOwner && utf8.ValidString(name) &&
		strings.IndexFunc(name, unicode.IsControl) < 0
}

// parse gives what a payload says, once its signature is checked.
func parse(payload []byte) (Licence, error) {
	end := head + int(payload[head-1])
	if end > len(payload) || !ownerName(string(payload[head:end])) {
		return Licence{}, ErrWrong
	}
	day := func(at []byte) Day { return Day(binary.BigEndian.Uint16(at)) }
	var number [8]byte
	copy(number[2:], payload[5:11])
	licence := Licence{
		Kind:         payload[4],
		Number:       binary.BigEndian.Uint64(number[:]),
		Issued:       day(payload[11:]),
		UpdatesUntil: day(payload[13:]),
		People:       binary.BigEndian.Uint16(payload[15:]),
		Owner:        string(payload[head:end]),
	}
	if licence.Issued == 0 {
		return Licence{}, ErrWrong
	}
	for rest := payload[end:]; len(rest) > 0; {
		if len(rest) < 2 || len(rest)-2 < int(rest[1]) {
			return Licence{}, ErrWrong
		}
		tag, value := rest[0], rest[2:2+int(rest[1])]
		rest = rest[2+int(rest[1]):]
		switch {
		case tag == tagEnds && len(value) == 2 && licence.Ends == 0:
			if licence.Ends = day(value); licence.Ends == 0 {
				return Licence{}, ErrWrong
			}
		case tag == tagFeature && len(value) > 2:
			name := string(value[2:])
			known := slices.ContainsFunc(licence.Features, func(g Grant) bool { return g.Feature == name })
			if !featureName(name) || known {
				return Licence{}, ErrWrong
			}
			licence.Features = append(licence.Features, Grant{Feature: name, Ends: day(value)})
		case tag == tagEnds || tag == tagFeature:
			return Licence{}, ErrWrong
		case tag < tagOptional:
			return Licence{}, ErrNewer
		}
	}
	return licence, nil
}
