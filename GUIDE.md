# Add licensing to your app

The app holds public keys and checks a pasted licence key offline. Optionally it also fetches a signed
list of revoked licences. `FORMAT.md` has the details; `myapp` and `MYAPP` below stand for your
product's id and prefix.

## Keys

Create the product in the issuing tool. Its public keys go into two files beside your code, one
`number key` line each:

| File | Holds the keys that sign | In the tool |
| --- | --- | --- |
| `keys.txt` | licences | Copy keys.txt |
| `list-keys.txt` | the revocation list | Copy list-keys.txt |

Paste what you copy as it is. There is more than one line if a spare or server key was made. These keys
are public and can be committed. If you may later sell through a server, make its key before your
first release, so that every copy of your app accepts what it signs.

## Rust

```toml
# Cargo.toml
[dependencies]
vindis = { git = "https://github.com/tomas-kucera/vindis", tag = "v0.1.0" }
```

Leave the `sign` feature off; it is for making keys.

```rust
// src/main.rs, with keys.txt and list-keys.txt in the folder above
use vindis::{Day, Error, Licence, Product, Standing, read_keys};

const ID: &str = "myapp";
const PREFIX: &str = "MYAPP";
const KEYS: &str = include_str!("../keys.txt");
const LIST_KEYS: &str = include_str!("../list-keys.txt");
/// The day a paid feature came out. It never changes for that feature.
const EXPORT_RELEASED: Day = Day::new(2027, 1, 5).unwrap();

/// What the app saves between starts, beside the pasted key.
#[derive(Default)]
struct Kept {
    /// The last list of revoked licences taken, as fetched.
    list: String,
    /// The licence found on a list, and the day it first was.
    listed: Option<(u64, Day)>,
    /// The latest day seen, so that a clock set back does not help.
    latest: Option<Day>,
}

fn with_product<T>(run: impl FnOnce(Product) -> T) -> T {
    let keys = read_keys(KEYS).expect("keys.txt");
    run(Product { id: ID, prefix: PREFIX, keys: &keys, refused: &[] })
}

fn read(pasted: &str) -> Result<Licence, Error> {
    with_product(|p| p.read(pasted))
}

/// Takes a fetched list if it is genuine and not older than the one kept.
fn take_list(kept: &mut Kept, fetched: &str) {
    let keys = read_keys(LIST_KEYS).expect("list-keys.txt");
    with_product(|p| {
        let Ok(new) = p.read_list(fetched, &keys) else { return };
        if p.read_list(&kept.list, &keys).is_ok_and(|old| new.number < old.number) {
            return;
        }
        kept.list = fetched.to_owned();
    });
}

/// `None` if the licence is not revoked.
fn standing(kept: &mut Kept, licence: &Licence, today: Day) -> Option<Standing> {
    let keys = read_keys(LIST_KEYS).expect("list-keys.txt");
    let list = with_product(|p| p.read_list(&kept.list, &keys)).ok()?;
    if !list.holds(licence.number) {
        kept.listed = None;
        return None;
    }
    let first = match kept.listed {
        Some((number, day)) if number == licence.number => day,
        _ => today,
    };
    kept.listed = Some((licence.number, first));
    Some(Standing::of(first, today))
}

fn today(kept: &mut Kept) -> Day {
    let day = Day::today().max(kept.latest.unwrap_or(Day::today()));
    kept.latest = Some(day);
    day
}

fn main() {
    let pasted = std::env::args().nth(1).unwrap_or_default();
    // Load these from your settings, and save them again.
    let mut kept = Kept::default();
    if let Some(file) = std::env::args().nth(2) {
        take_list(&mut kept, &std::fs::read_to_string(file).unwrap_or_default());
    }

    let licence = match read(&pasted) {
        Ok(licence) => licence,
        Err(message) => return println!("{message}"),
    };
    let today = today(&mut kept);
    match standing(&mut kept, &licence, today) {
        Some(Standing::Refused) => return println!("{}", Error::Refused),
        Some(Standing::Warned { stops }) => println!("This licence stops on {stops}."),
        None => {}
    }
    println!("Licensed to {}", licence.owner);
    println!("Export: {}", licence.opens("export", EXPORT_RELEASED, today));
}
```

A `Day` is saved as text: write it with `to_string()`, read it with `Day::read`.

## Go

```sh
go get github.com/tomas-kucera/vindis/go@v0.1.0
```

```go
// main.go, with keys.txt and list-keys.txt beside it
package main

import (
	_ "embed"
	"fmt"
	"os"

	vindis "github.com/tomas-kucera/vindis/go"
)

const (
	id     = "myapp"
	prefix = "MYAPP"
)

//go:embed keys.txt
var keysText string

//go:embed list-keys.txt
var listKeysText string

// The day a paid feature came out. It never changes for that feature.
var exportReleased, _ = vindis.NewDay(2027, 1, 5)

// Kept is what the app saves between starts, beside the pasted key.
type Kept struct {
	List      string     // the last list of revoked licences taken, as fetched
	Listed    uint64     // the licence found on a list
	FirstSeen vindis.Day // the day it first was; 0 for never
	Latest    vindis.Day // the latest day seen, so that a clock set back does not help
}

func product() vindis.Product {
	keys, ok := vindis.ReadKeys(keysText)
	if !ok {
		panic("keys.txt")
	}
	return vindis.Product{ID: id, Prefix: prefix, Keys: keys}
}

func readList(text string) (vindis.RefusedList, error) {
	keys, ok := vindis.ReadKeys(listKeysText)
	if !ok {
		panic("list-keys.txt")
	}
	return product().ReadList(text, keys)
}

// takeList takes a fetched list if it is genuine and not older than the one kept.
func takeList(kept *Kept, fetched string) {
	list, err := readList(fetched)
	if err != nil {
		return
	}
	if old, err := readList(kept.List); err == nil && list.Number < old.Number {
		return
	}
	kept.List = fetched
}

// standing gives the day the licence stops if it is revoked, else 0.
func standing(kept *Kept, licence vindis.Licence, today vindis.Day) (stops vindis.Day, refused bool) {
	list, err := readList(kept.List)
	if err != nil {
		return 0, false
	}
	if !list.Holds(licence.Number) {
		kept.Listed, kept.FirstSeen = 0, 0
		return 0, false
	}
	if kept.Listed != licence.Number || kept.FirstSeen == 0 {
		kept.Listed, kept.FirstSeen = licence.Number, today
	}
	return vindis.Standing(kept.FirstSeen, today)
}

func today(kept *Kept) vindis.Day {
	kept.Latest = max(kept.Latest, vindis.Today())
	return kept.Latest
}

func main() {
	args := append(os.Args[1:], "", "")
	// Load these from your settings, and save them again.
	var kept Kept
	if args[1] != "" {
		fetched, _ := os.ReadFile(args[1])
		takeList(&kept, string(fetched))
	}

	licence, err := product().Read(args[0])
	if err != nil {
		fmt.Println(err)
		return
	}
	day := today(&kept)
	stops, refused := standing(&kept, licence, day)
	if refused {
		fmt.Println(vindis.ErrRefused)
		return
	}
	if stops != 0 {
		fmt.Printf("This licence stops on %v.\n", stops)
	}
	fmt.Println("Licensed to", licence.Owner)
	fmt.Println("Export:", licence.Opens("export", exportReleased, day))
}
```

A `Day` is a number and can be saved as it is.

## What your app decides

- **Save** the pasted key and `Kept`. Read the key again at each start; do not save "is licensed".
- **Fetch** the list now and then, such as with the check for updates. If that fails, carry on. Without
  revocation, leave out `list-keys.txt` and everything about the list.
- **Features**: `opens(name, released, today)` is true if the licence has not ended and either the
  feature came out before the licence's updates ended, or the licence grants it by name. Names must be
  those you give the product in the issuing tool.
- **Kind and people**: they mean what you say they mean. Nothing enforces them for you.
- **Limits**: offline checks stop casual sharing, not somebody who changes the app.

## Try it

In the issuing tool, make a licence for your product, then:

```sh
cargo run -- "MYAPP-…"                       # or: go run . "MYAPP-…"
cargo run -- "MYAPP-…" refused-list.txt      # after revoking it and publishing the list
```

The first prints the owner; the second adds the day the licence stops.
