# huffman coder in rust

this implementation is able to shrink files by about 25% to 50%

can't say the same thing for smaller files, tiny files can actually grow with the header overhead

### commands
```bash
# with debug symbols + human readable headers
make debug
# build
make build
# run tests
make test
# clean
make clean
```

### usage
```bash
# generate an encoded file .huffman
huffman encode file.txt ./
# or create a sibling file
huffman encode file.txt
# decode a file
huffman decode file.txt.huffman ./decoded/
huffman decode file.txt.huffman
```
