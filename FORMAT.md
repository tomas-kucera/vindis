# Licence key, format 1

## Text

`PREFIX-XXXXXXXX-XXXXXXXX-…`

- `PREFIX`: the product's, capital letters and digits.
- The rest: base32 (`A–Z2–7`, no padding) of the payload followed by its signature.
- Reading ignores case and everything that is not an ASCII letter or digit.
- Unused bits of the last letter are zero, and there is no spare letter.

## Signature

Ed25519, 64 bytes, strict verification, over:

`"Vindis licence 1" 0x00 <product id> 0x00 <payload>`

So a key of one product is never accepted by another.

## Payload

Numbers are big-endian. A day is a number: 1 is 2020-01-01; 0 means none.

| Bytes | What |
| --- | --- |
| 1 | Format: 1 |
| 2 | Length of the whole payload |
| 1 | Number of the signing key |
| 1 | Kind; its meaning is the product's |
| 6 | Licence number |
| 2 | Day of issue |
| 2 | Updates until: features that came out up to this day are covered; 0 for all |
| 2 | People |
| 1 | Length of the owner's name |
| n | Owner's name, UTF-8, 1 to 120 bytes, no control characters |
| … | Fields, up to the length |

## Fields

Each: tag (1 byte), length (1 byte), value.

| Tag | What | Value |
| --- | --- | --- |
| 1 | Licence ends after this day | day (2), not 0; at most once |
| 2 | Feature granted | day it ends (2, 0 for never), then its name: 1 to 40 of `a–z 0–9 . _ -`; each name once |

A reader that does not know a tag:

- tag below 128: the key is for a newer version (it may restrict something)
- tag 128 or above: skips it

## Order of checks

| Result | When |
| --- | --- |
| Not a key | Does not start with the prefix |
| Not whole | Shorter than it says (checked before the unused bits) |
| Wrong | Not base32, longer than it says, spare letter or bits, bad signature, bad content |
| Newer | Format above 1, unknown signing key, unknown tag below 128 |
| Refused | Licence number is on the app's refused list |

## What the app decides

- The reader needs no clock. The app asks whether the licence has ended, and guards its own clock.
- A feature is open if the licence has not ended, and either it came out by "updates until" or it is granted and the grant has not ended.
- The meaning of kind and people is the app's.

# Refused list, format 1

A text file the app fetches, such as with its check for updates. The app sends nothing.

```
Vindis refused 1
key: 1
list: 1798200000
day: 2027-01-05
0A3F-92C1-77E0
signature: <128 hex digits>
```

- Lines: header, number of the list key, list number, day of issue, then one licence number per line.
- `signature` is the last line: Ed25519, strict, over `"Vindis refused 1" 0x00 <product id> 0x00 <body>`.
- The body is every line before the signature, each ended by one line feed. So changed line ends do no harm.
- List keys are not the keys that sign licences. The app has their public halves.

| Result | When |
| --- | --- |
| Not a list | Does not start with `Vindis refused ` |
| Newer | Format above 1, or unknown list key |
| Wrong | Anything else that is not right, including a bad signature |

## What the app does

- Cannot fetch the list, or cannot read it: carries on with what it had.
- Keeps the list, and takes a new one only if its list number is not lower.
- Its licence is on the list: notes the day it first saw that, warns for 14 days, then stops accepting the licence.
- Its licence is no longer on a newer list: forgets that day.

The libraries' `Kept` does all this, as text the app saves. It is the libraries' own and not part of
this format.

