package vindis

import (
	"strconv"
	"strings"
	"time"
)

// Day is a day of the calendar, counted from the end of 2019: 1 is 1 January 2020. 0 is no day.
type Day uint16

var start = time.Date(2019, time.December, 31, 0, 0, 0, 0, time.UTC)

const secondsInDay = 86_400

func since(t time.Time) int64 { return (t.Unix() - start.Unix()) / secondsInDay }

// NewDay is false if there is no such day, or it is out of range (2020 to 2198).
func NewDay(year, month, day int) (Day, bool) {
	if year < 2020 || year > 2198 || month < 1 || month > 12 || day < 1 || day > 31 {
		return 0, false
	}
	t := time.Date(year, time.Month(month), day, 0, 0, 0, 0, time.UTC)
	// A day the month does not have runs into the next one.
	if t.Day() != day {
		return 0, false
	}
	return Day(since(t)), true
}

// Today is today, in world time.
func Today() Day {
	return Day(min(max(since(time.Now()), 1), 0xffff))
}

// After is the day this many days later.
func (d Day) After(days uint16) Day {
	return Day(min(uint32(d)+uint32(days), 0xffff))
}

// Until is how many days later is after this one; 0 if it is not.
func (d Day) Until(later Day) uint16 {
	return uint16(max(later, d) - d)
}

func (d Day) time() time.Time { return start.AddDate(0, 0, int(d)) }

// NextYear is the same day a year later; 28 February for the 29th.
func (d Day) NextYear() Day {
	y, m, day := d.time().Date()
	if next, ok := NewDay(y+1, int(m), day); ok {
		return next
	}
	if next, ok := NewDay(y+1, int(m), day-1); ok {
		return next
	}
	return d
}

// String writes a day as 2027-01-05.
func (d Day) String() string { return d.time().Format("2006-01-02") }

// ParseDay reads 2027-01-05.
func ParseDay(text string) (Day, bool) {
	parts := strings.SplitN(strings.TrimSpace(text), "-", 3)
	if len(parts) != 3 {
		return 0, false
	}
	var n [3]int
	for i, part := range parts {
		value, err := strconv.Atoi(part)
		if err != nil {
			return 0, false
		}
		n[i] = value
	}
	return NewDay(n[0], n[1], n[2])
}
