.PHONY: all
all:
	cargo build
	cp target/x86_64-unknown-none/debug/james-os kernel

.PHONY: clean
clean:
	cargo clean
	rm -rf kernel