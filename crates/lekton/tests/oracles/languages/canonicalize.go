// Prints the SHA-256 of the canonical form of each dataset of a file, one per line, or `-`.
package main

import (
	"crypto/sha256"
	"fmt"
	"os"
	"regexp"

	"github.com/piprate/json-gold/ld"
)

func main() {
	text, err := os.ReadFile(os.Args[1])
	if err != nil {
		panic(err)
	}
	for _, dataset := range regexp.MustCompile(`(?m)^#.*\n`).Split(string(text), -1) {
		if dataset == "" {
			continue
		}
		options := ld.NewJsonLdOptions("")
		options.InputFormat = "application/n-quads"
		options.Format = "application/n-quads"
		options.Algorithm = "URDNA2015"
		form, err := ld.NewJsonLdProcessor().Normalize(dataset, options)
		if err != nil {
			fmt.Fprintln(os.Stderr, err)
			fmt.Println("-")
			continue
		}
		fmt.Printf("%x\n", sha256.Sum256([]byte(form.(string))))
	}
}
