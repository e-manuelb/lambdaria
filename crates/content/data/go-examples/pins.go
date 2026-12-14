// The pin table of the Go examples (ADR 034, "Go"): one blank import per
// pinned module, so `go mod tidy` keeps every pin in go.mod and go.sum. The
// build constraint keeps this file out of every example's build; no example
// imports it. pins.toml maps each pin name to the import paths it allows.

//go:build pins

package goexamples

import (
	_ "github.com/coder/websocket"
	_ "github.com/jackc/pgx/v5"
	_ "github.com/jackc/pgx/v5/pgxpool"
	_ "golang.org/x/sync/errgroup"
	_ "golang.org/x/sync/semaphore"
)
