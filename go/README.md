# Vindis for Go

Reads licence keys and refused lists (`../FORMAT.md`). Standard library only.

```sh
go get github.com/tomas-kucera/vindis/go@v0.2.0
```

```go
import vindis "github.com/tomas-kucera/vindis/go"

keys, _ := vindis.ReadKeys(publicKeys) // the files the issuing tool gives you
product := vindis.Product{ID: "example", Prefix: "EXAMPLE", Keys: keys}

licence, err := product.Read(pasted) // err is a message to show
if err != nil {
	return err
}
opens := licence.Opens("export.pdf", released, vindis.Today())
```

An app that keeps state (the revocation list, the 14-day warning, a clock set back) uses `Kept`:

```go
kept := vindis.ReadKept(saved)           // what kept.String() gave last time
product.TakeList(&kept, fetched, listKeys) // listKeys: not the keys of licences
checked, err := product.Check(&kept, pasted, listKeys, vindis.Today())
save(kept.String())                      // also after an error
// checked.Licence, checked.Today, checked.Stops (0 if not revoked)
```

The whole of it is in `../GUIDE.md`.
