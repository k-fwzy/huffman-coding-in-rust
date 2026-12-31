# you are free to move the binaries wherever you want

debug:
	mkdir -p dbg
	cargo build
	cp target/debug/huffman ./dbg

build:
	mkdir -p bin
	cargo build --release
	cp target/release/huffman ./bin

test:
	cargo test

clean:
	cargo clean
	rm -rf bin