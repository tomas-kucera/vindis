package vindis

import (
	"encoding/json"
	"errors"
	"os"
	"reflect"
	"strconv"
	"strings"
	"testing"
)

type vectors struct {
	Product, Prefix string
	PublicKeys      map[uint8]string
	Refused         []string
	Cases           []struct {
		Name, Key, Error string
		Licence          *struct {
			Kind               uint8
			Number, Issued     string
			UpdatesUntil, Ends *string
			People             uint16
			Owner              string
			Features           []struct {
				Feature string
				Ends    *string
			}
		}
	}
	Runs []struct {
		Name, Fetched, Key, Clock, Today, Error, Kept string
		Stops                                         *string
	}
	Lists []struct {
		Name, Text, Error string
		List              *struct {
			Number  uint64
			Issued  string
			Refused []string
		}
	}
}

func day(t *testing.T, text *string) Day {
	t.Helper()
	if text == nil {
		return 0
	}
	d, ok := ParseDay(*text)
	if !ok {
		t.Fatalf("not a day: %s", *text)
	}
	return d
}

func number_(t *testing.T, name string) uint64 {
	t.Helper()
	n, ok := NumberOf(name)
	if !ok {
		t.Fatalf("not a number: %s", name)
	}
	return n
}

func load(t *testing.T) (vectors, Product, map[uint8]PublicKey) {
	t.Helper()
	text, err := os.ReadFile("../testdata/vectors.json")
	if err != nil {
		t.Fatal(err)
	}
	var v vectors
	if err := json.Unmarshal(text, &v); err != nil {
		t.Fatal(err)
	}
	lines := ""
	for n, key := range v.PublicKeys {
		lines += "# test\n" + string(appendUint(nil, n)) + " " + key + "\r\n"
	}
	keys, ok := ReadKeys(lines)
	if !ok || len(keys) == 0 {
		t.Fatal("keys")
	}
	p := Product{ID: v.Product, Prefix: v.Prefix, Keys: keys}
	for _, name := range v.Refused {
		p.Refused = append(p.Refused, number_(t, name))
	}
	return v, p, keys
}

func appendUint(to []byte, n uint8) []byte { return strconv.AppendUint(to, uint64(n), 10) }

func TestKeys(t *testing.T) {
	v, p, _ := load(t)
	errs := map[string]error{
		"NotAKey": ErrNotAKey, "NotWhole": ErrNotWhole, "Wrong": ErrWrong,
		"Newer": ErrNewer, "Refused": ErrRefused,
	}
	for _, c := range v.Cases {
		got, err := p.Read(c.Key)
		if c.Licence == nil {
			if !errors.Is(err, errs[c.Error]) || errs[c.Error] == nil {
				t.Errorf("%s: %v, not %s", c.Name, err, c.Error)
			}
			continue
		}
		l := c.Licence
		want := Licence{
			Kind: l.Kind, Number: number_(t, l.Number), Issued: day(t, &l.Issued),
			UpdatesUntil: day(t, l.UpdatesUntil), Ends: day(t, l.Ends),
			People: l.People, Owner: l.Owner,
		}
		for _, g := range l.Features {
			want.Features = append(want.Features, Grant{g.Feature, day(t, g.Ends)})
		}
		if err != nil || !reflect.DeepEqual(got, want) {
			t.Errorf("%s: %+v %v", c.Name, got, err)
		}
	}
}

func TestLists(t *testing.T) {
	v, p, keys := load(t)
	errs := map[string]error{"NotAList": ErrNotAList, "Wrong": ErrListWrong, "Newer": ErrListNewer}
	for _, c := range v.Lists {
		got, err := p.ReadList(c.Text, keys)
		if c.List == nil {
			if !errors.Is(err, errs[c.Error]) || errs[c.Error] == nil {
				t.Errorf("%s: %v, not %s", c.Name, err, c.Error)
			}
			continue
		}
		want := RefusedList{Number: c.List.Number, Issued: day(t, &c.List.Issued)}
		for _, name := range c.List.Refused {
			want.Refused = append(want.Refused, number_(t, name))
		}
		if err != nil || !reflect.DeepEqual(got, want) {
			t.Errorf("%s: %+v %v", c.Name, got, err)
		}
	}
}

// The same starts as in the Rust tests, with the same text kept after each.
func TestRuns(t *testing.T) {
	v, p, keys := load(t)
	p.Refused = nil
	if len(v.Runs) == 0 {
		t.Fatal("no runs")
	}
	text := ""
	for _, r := range v.Runs {
		kept := ReadKept(text)
		if r.Fetched != "" {
			p.TakeList(&kept, r.Fetched, keys)
		}
		got, err := p.Check(&kept, r.Key, keys, day(t, &r.Clock))
		if r.Error != "" {
			if r.Error != "Refused" || !errors.Is(err, ErrRefused) {
				t.Errorf("%s: %v, not %s", r.Name, err, r.Error)
			}
		} else if err != nil || got.Today != day(t, &r.Today) || got.Stops != day(t, r.Stops) {
			t.Errorf("%s: %v %v %v", r.Name, got.Today, got.Stops, err)
		}
		if text = kept.String(); text != r.Kept {
			t.Errorf("%s: kept\n%s\nnot\n%s", r.Name, text, r.Kept)
		}
		crlf := ReadKept(strings.ReplaceAll(text, "\n", "\r\n"))
		if strings.ReplaceAll(crlf.String(), "\r\n", "\n") != text {
			t.Errorf("%s: other line ends", r.Name)
		}
	}
}

func TestDays(t *testing.T) {
	d, ok := NewDay(2020, 1, 1)
	if !ok || d != 1 {
		t.Fatal("first day")
	}
	for range 60_000 {
		if back, ok := ParseDay(d.String()); !ok || back != d {
			t.Fatal(d.String())
		}
		d++
	}
	for _, text := range []string{"", "2027", "2027-02-29", "2027-13-01", "2027-04-31", "2019-12-31", "a-b-c", "2027-1-0"} {
		if _, ok := ParseDay(text); ok {
			t.Errorf("read %q", text)
		}
	}
	for from, to := range map[string]string{"2027-01-05": "2028-01-05", "2028-02-29": "2029-02-28"} {
		if got := day(t, &from).NextYear().String(); got != to {
			t.Errorf("%s: %s", from, got)
		}
	}
}

func TestRules(t *testing.T) {
	l := Licence{UpdatesUntil: 10, Ends: 20, Features: []Grant{{"beta", 15}}}
	if !l.Opens("x", 10, 20) || l.Opens("x", 11, 20) || l.Opens("x", 1, 21) {
		t.Error("covered")
	}
	if !l.Opens("beta", 11, 15) || l.Opens("beta", 11, 16) {
		t.Error("granted")
	}
	if stops, refused := Standing(100, 113); stops != 114 || refused {
		t.Error("warned")
	}
	if _, refused := Standing(100, 114); !refused {
		t.Error("refused")
	}
}
