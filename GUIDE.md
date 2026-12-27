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
vindis = { git = "https://github.com/tomas-kucera/vindis", tag = "v0.2.0" }
```

Leave the `sign` feature off; it is for making keys.

```rust
// src/main.rs, with keys.txt and list-keys.txt in the folder above
use vindis::{Day, Kept, Product, read_keys};

const ID: &str = "myapp";
const PREFIX: &str = "MYAPP";
const KEYS: &str = include_str!("../keys.txt");
const LIST_KEYS: &str = include_str!("../list-keys.txt");
/// The day a paid feature came out. It never changes for that feature.
const EXPORT_RELEASED: Day = Day::new(2027, 1, 5).unwrap();
/// Where the app keeps `Kept` between starts: a file in its settings folder, or a setting.
const SAVED: &str = "licence-state.txt";

fn main() {
    let keys = read_keys(KEYS).expect("keys.txt");
    let list_keys = read_keys(LIST_KEYS).expect("list-keys.txt");
    let product = Product { id: ID, prefix: PREFIX, keys: &keys, refused: &[] };

    let pasted = std::env::args().nth(1).unwrap_or_default();
    let mut kept = Kept::read(&std::fs::read_to_string(SAVED).unwrap_or_default());
    // A fetched list of revoked licences; here a file, to try it.
    if let Some(file) = std::env::args().nth(2) {
        let fetched = std::fs::read_to_string(file).unwrap_or_default();
        if let Err(message) = product.take_list(&mut kept, &fetched, &list_keys) {
            eprintln!("{message}");
        }
    }

    let checked = product.check(&mut kept, &pasted, &list_keys, Day::today());
    // Also after an error: it holds the latest day seen.
    std::fs::write(SAVED, kept.to_string()).expect("saved");

    let checked = match checked {
        Ok(checked) => checked,
        Err(message) => return println!("{message}"),
    };
    if let Some(stops) = checked.stops {
        println!("This licence stops on {stops}.");
    }
    let licence = checked.licence;
    println!("Licensed to {}", licence.owner);
    println!("Export: {}", licence.opens("export", EXPORT_RELEASED, checked.today));
}
```

## Go

```sh
go get github.com/tomas-kucera/vindis/go@v0.2.0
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

//go:embed keys.txt
var keysText string

//go:embed list-keys.txt
var listKeysText string

// The day a paid feature came out. It never changes for that feature.
var exportReleased, _ = vindis.NewDay(2027, 1, 5)

// Where the app keeps Kept between starts: a file in its settings folder, or a setting.
const saved = "licence-state.txt"

func main() {
	keys, ok := vindis.ReadKeys(keysText)
	listKeys, listed := vindis.ReadKeys(listKeysText)
	if !ok || !listed {
		panic("keys.txt or list-keys.txt")
	}
	product := vindis.Product{ID: "myapp", Prefix: "MYAPP", Keys: keys}

	args := append(os.Args[1:], "", "")
	text, _ := os.ReadFile(saved)
	kept := vindis.ReadKept(string(text))
	// A fetched list of revoked licences; here a file, to try it.
	if args[1] != "" {
		fetched, _ := os.ReadFile(args[1])
		if _, err := product.TakeList(&kept, string(fetched), listKeys); err != nil {
			fmt.Fprintln(os.Stderr, err)
		}
	}

	checked, err := product.Check(&kept, args[0], listKeys, vindis.Today())
	// Also after an error: it holds the latest day seen.
	if failed := os.WriteFile(saved, []byte(kept.String()), 0o600); failed != nil {
		panic(failed)
	}
	if err != nil {
		fmt.Println(err)
		return
	}
	if checked.Stops != 0 {
		fmt.Printf("This licence stops on %v.\n", checked.Stops)
	}
	fmt.Println("Licensed to", checked.Licence.Owner)
	fmt.Println("Export:", checked.Licence.Opens("export", exportReleased, checked.Today))
}
```

## TypeScript (Electron)

```sh
npm install github:tomas-kucera/vindis#v0.3.0
```

It compiles itself on install and needs nothing else at run time; newer npm may ask you to approve that
step. Use it in the main process only.

```ts
// licensing.ts, with keys.txt and list-keys.txt in the folder above the compiled file
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { formatDay, Kept, LicenceError, ListError, newDay, Product, readKeys, today } from "vindis";

const keys = readKeys(readFileSync(join(__dirname, "../keys.txt"), "utf8"));
const listKeys = readKeys(readFileSync(join(__dirname, "../list-keys.txt"), "utf8"));
if (!keys || !listKeys) throw new Error("keys.txt or list-keys.txt");
const product = new Product({ id: "myapp", prefix: "MYAPP", keys });
/** The day a paid feature came out. It never changes for that feature. */
const exportReleased = newDay(2027, 1, 5)!;

/** `saved` is where the app keeps `Kept`; `fetched` is a list of revoked licences, if one was got. */
export function licence(saved: string, pasted: string, fetched?: string) {
  let text = "";
  try {
    text = readFileSync(saved, "utf8");
  } catch {
    // The first start.
  }
  const kept = Kept.read(text);
  try {
    if (fetched !== undefined) {
      try {
        product.takeList(kept, fetched, listKeys!);
      } catch (error) {
        if (!(error instanceof ListError)) throw error;
        console.error(error.message);
      }
    }
    const { licence, today: day, stops } = product.check(kept, pasted, listKeys!, today());
    return {
      owner: licence.owner,
      export: licence.opens("export", exportReleased, day),
      stops: stops === null ? null : formatDay(stops),
    };
  } catch (error) {
    if (!(error instanceof LicenceError)) throw error;
    return { error: error.message };
  } finally {
    // Also after an error: it holds the latest day seen.
    writeFileSync(saved, kept.toString());
  }
}
```

```ts
// main.ts: the window asks, the main process decides
ipcMain.handle("licence", (_event, pasted: string) =>
  licence(join(app.getPath("userData"), "licence-state.txt"), pasted),
);
```

A packaged app's JavaScript is easy to change, more so than a compiled program.

## What your app decides

- **Save** the pasted key and the text of `Kept`. Check the key again at each start; do not save "is
  licensed". `Kept` holds the latest day seen (so a clock set back does not help), the last list of
  revoked licences and when this licence was first found on it.
- **Fetch** the list now and then, such as with the check for updates, give it to `take_list`
  (`TakeList`) and check again. If fetching fails, carry on. Without revocation, pass no list keys and
  leave out `list-keys.txt` and `take_list`.
- **A clock set ahead** by mistake and then corrected still counts: the app goes by the latest day it
  has seen. Deleting what you saved starts anew.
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
