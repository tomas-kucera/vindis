# Vindis for Go

Reads licence keys and refused lists (`../FORMAT.md`). Standard library only.

```sh
go get github.com/tomas-kucera/vindis/go@v0.1.0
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

The refused list, fetched with the check for updates:

```go
list, err := product.ReadList(text, listKeys) // listKeys: not the keys of licences
if err == nil && list.Number >= kept && list.Holds(licence.Number) {
	stops, refused := vindis.Standing(firstSeen, vindis.Today()) // the app keeps firstSeen
}
```
