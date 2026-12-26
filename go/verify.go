package vindis

import (
	"crypto/ed25519"
	"encoding/hex"
)

// PublicKey is an Ed25519 public key.
type PublicKey [ed25519.PublicKeySize]byte

// The eight points of small order, as they are written.
var smallOrder = map[string]bool{
	"0100000000000000000000000000000000000000000000000000000000000000": true,
	"ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f": true,
	"0000000000000000000000000000000000000000000000000000000000000000": true,
	"0000000000000000000000000000000000000000000000000000000000000080": true,
	"26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05": true,
	"26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc85": true,
	"c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a": true,
	"c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa": true,
}

// verify is strict verification: the standard library's, which alone would also take a key or the
// first half of a signature of small order.
func verify(key PublicKey, message, signature []byte) bool {
	return len(signature) == ed25519.SignatureSize &&
		!smallOrder[hex.EncodeToString(key[:])] &&
		!smallOrder[hex.EncodeToString(signature[:32])] &&
		ed25519.Verify(key[:], message, signature)
}

func purposed(purpose, id string, body []byte) []byte {
	return append([]byte(purpose+"\x00"+id+"\x00"), body...)
}
