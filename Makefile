# NixBoost build and install targets
PREFIX ?= /usr/local
BINDIR ?= $(PREFIX)/bin

.PHONY: all build install clean test fmt

all: build

build:
	cargo build --release --locked

test:
	cargo test --locked

fmt:
	cargo fmt --all -- --check

install: build
	install -Dm755 target/release/nixboost $(DESTDIR)$(BINDIR)/nixboost

clean:
	cargo clean
