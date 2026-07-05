.PHONY: run build clean release

QEMU_DISPLAY ?= sdl,window-size=640x400

run:
	cargo run -Z json-target-spec --release -- -display $(QEMU_DISPLAY)

release:
	cargo run -Z json-target-spec --release -- -display $(QEMU_DISPLAY)

run-fit:
	cargo run -Z json-target-spec --release -- -display cocoa,zoom-to-fit=on

build:
	cargo build -Z json-target-spec

clean:
	cargo clean
