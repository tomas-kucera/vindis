package vindis

import (
	"encoding/hex"
	"fmt"
	"strconv"
	"strings"
)

// NameOf is a licence number as people see it, such as 0A3F-92C1-77E0.
func NameOf(number uint64) string {
	h := fmt.Sprintf("%012X", number)
	return h[:4] + "-" + h[4:8] + "-" + h[8:]
}

// NumberOf reads a licence number written by NameOf.
func NumberOf(name string) (uint64, bool) {
	h := strings.ReplaceAll(name, "-", "")
	if len(h) != 12 {
		return 0, false
	}
	n, err := strconv.ParseUint(h, 16, 64)
	return n, err == nil
}

// The lines that say something: not empty, not a comment.
func entries(text string) []string {
	var out []string
	for _, line := range lines(text) {
		if line = strings.TrimSpace(line); line != "" && !strings.HasPrefix(line, "#") {
			out = append(out, line)
		}
	}
	return out
}

// ReadKeys reads a list of public keys, one per line: number, public key in hex.
// It is false if any line is not right.
func ReadKeys(text string) (map[uint8]PublicKey, bool) {
	keys := map[uint8]PublicKey{}
	for _, line := range entries(text) {
		written, hexKey, found := strings.Cut(line, " ")
		n, good := number(written, 8)
		key, err := hex.DecodeString(strings.TrimSpace(hexKey))
		if !found || !good || err != nil || len(key) != len(PublicKey{}) {
			return nil, false
		}
		// The first of two with one number counts.
		if _, known := keys[uint8(n)]; !known {
			keys[uint8(n)] = PublicKey(key)
		}
	}
	return keys, true
}

// ReadRefused reads a list of refused licences, one licence number per line.
// It is false if any line is not right.
func ReadRefused(text string) ([]uint64, bool) {
	var out []uint64
	for _, line := range entries(text) {
		n, ok := NumberOf(line)
		if !ok {
			return nil, false
		}
		out = append(out, n)
	}
	return out, true
}

const letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZ234567"

// The bytes, and whether the text is the one way to write them: no spare letter, unused bits zero.
// A key that was cut off is often not, and must still be told apart by its length.
func fromBase32(text string) (out []byte, exact, ok bool) {
	held, bits := uint32(0), 0
	for _, letter := range []byte(text) {
		value := strings.IndexByte(letters, letter)
		if value < 0 {
			return nil, false, false
		}
		held = held<<5 | uint32(value)
		bits += 5
		if bits >= 8 {
			bits -= 8
			out = append(out, byte(held>>bits))
		}
		held &= 1<<bits - 1
	}
	return out, bits < 5 && held == 0, true
}
