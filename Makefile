.PHONY: run build clean test release

QEMU_DISPLAY ?= cocoa,zoom-to-fit=on

run:
	cd kernel && cargo run -Z json-target-spec -- -display $(QEMU_DISPLAY)

release:
	cd kernel && cargo run -Z json-target-spec --release -- -display $(QEMU_DISPLAY)

build:
	cd kernel && cargo build -Z json-target-spec

test:
	cargo test -p font -p canvas

clean:
	cargo clean
