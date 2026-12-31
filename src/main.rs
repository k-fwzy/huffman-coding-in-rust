use anyhow::{ anyhow,
              Result };
use std::{ collections::HashMap,
            env,
            fs::{ self,
                    OpenOptions, },
            io::{ BufWriter,
                        Write, },
            path::{ Path,
                    PathBuf, },
            process, };

mod
    huffman
{
    use std::collections
           ::{ HashMap,
               BinaryHeap, };
    use std::cmp
           ::Reverse;

    type Link = Option<Box<Node>>;
    #[derive(Debug,
                Eq,
                Ord,
                Clone,
            PartialEq,
            PartialOrd)]
    struct Node { weight: usize,
                character: Option<char>,
                            left: Link,
                            right: Link, }
    impl
        Node
    {
        pub fn
        new(
            weight: usize,
            character: Option<char>,
            left: Link,
            right: Link
        ) -> Self {
            Self { character,
                      weight,
                        left,
                       right, }
        }
    }

    #[cfg(debug_assertions)]
        type Code = String;

    #[cfg(not(debug_assertions))]
        type Code = (Vec<u8>, usize);
    type CodeBook = HashMap<char, Code>;

    pub fn
    encode(
        text: &str
    ) -> Result<(Vec<u8>,
                    usize,
                    CodeBook),
                &'static str>
    {
        if text.is_empty() {
            return Err("text is empty");
        }

        let mut seen_chars = HashMap::<char,
                                        usize>
                                    ::new();

        for c in text.chars() {
            let weight = seen_chars.entry(c)
                                   .or_insert(0);
            *weight = weight.checked_add(1)
                            .ok_or("overflow")?;
        }

        let mut min_heap = BinaryHeap::<Reverse<Node>>
                                     ::new();

        for (&character, &weight) in &seen_chars {
            let node = Node::new(weight,
                                Some(character),
                                            None,
                                            None);
            min_heap.push(Reverse(node));
        }

        while min_heap.len() > 1 {
            let left = min_heap.pop()
                               .unwrap();
            let right = min_heap.pop()
                                .unwrap();

            let sum_weight: usize = left.0
                                        .weight
                                        .checked_add(right.0
                                                          .weight)
                                        .ok_or("overflow")?;
            let parent = Node::new(sum_weight,
                                    None,
                                    Some(Box::new(left.0)),
                                    Some(Box::new(right.0)));
            min_heap.push(Reverse(parent));
        }

        let min_heap_top = min_heap.peek()
                                   .map(|Reverse(node)|
                                            node)
                                    .unwrap();

        fn
        _push_bit(
            bytes: &mut Vec<u8>,
            bit_count: &mut usize,
            bit: bool
        ) {
            if *bit_count % 8 == 0 {
                bytes.push(0);
            }

            if bit {
                bytes[*bit_count / 8] |= 1 << (7 - *bit_count % 8);
            }
            *bit_count += 1;
        }

        #[cfg(debug_assertions)]
        fn
        _gen_code(
            node: &Node,
            prefix: &mut String,
            codes: &mut HashMap<char,
                                String>
        ) {
            if node.left
                   .is_none() &&
                node.right
                    .is_none()
            {
                if let Some(character) = node.character {
                    let code: String =
                        match prefix.is_empty() {
                            true => "0".to_string(),
                            _ => prefix.clone()
                        };
                    codes.insert(character,
                                        code);
                }
            }

            if let Some(left) = node.left
                                    .as_deref()
            {
                prefix.push('0');
                _gen_code(left,
                        prefix,
                        codes);

                prefix.pop();
            }

            if let Some(right) = node.right
                                     .as_deref()
            {
                prefix.push('1');
                _gen_code(right,
                            prefix,
                            codes);
                prefix.pop();
            }
        }/* fn _gen_code (as string bits) */

        #[cfg(not(debug_assertions))]
        fn
        _gen_code(
            node: &Node,
            path: &mut Vec<bool>,
            codes: &mut HashMap<char,
                                (Vec<u8>,
                                 usize)>
        ) {
            if node.left
                   .is_none() &&
                node.right
                    .is_none()
            {
                if let Some(character) = node.character {
                    let bit_count: usize = path.len()
                                               .max(1);
                    let mut bytes = vec![0; bit_count.div_ceil(8)];

                    for (i, &bit) in path.iter()
                                         .enumerate()
                    {
                        if bit {
                            bytes[i / 8] |= 1 << (7 - i % 8);
                        }
                    }
                    codes.insert(character,
                                (bytes,
                                bit_count));
                }
                return;
            }

            if let Some(left) = node.left
                                    .as_deref()
            {
                path.push(false);
                _gen_code(left,
                            path,
                            codes);
                path.pop();
            }

            if let Some(right) = node.right
                                     .as_deref()
            {
                path.push(true);
                _gen_code(right,
                            path,
                            codes);
                path.pop();
            }
        }/* fn _gen_code as byte array*/

        #[cfg(debug_assertions)] {
            let mut path = String::new();
            let mut huffman_code_str_bit = HashMap::<char,
                                                    String>
                                                  ::new();
            _gen_code(min_heap_top,
                    &mut path,
                    &mut huffman_code_str_bit);

            let mut out_bytes = Vec::<u8>
                                   ::new();
            let mut out_bit_count = 0;

            for character in text.chars() {
                let code: &str =
                    huffman_code_str_bit.get(&character)
                                        .ok_or("missing huffman code")?;
                for bit in code.bytes() {
                    _push_bit(&mut out_bytes,
                                &mut out_bit_count,
                                        bit == b'1');
                }
            }
            Ok((out_bytes,
                out_bit_count,
                huffman_code_str_bit))
        }

        #[cfg(not(debug_assertions))] {
            let mut path = Vec::<bool>
                              ::new();
            let mut huffman_code_bytes = HashMap::<char,
                                                   (Vec<u8>,
                                                        usize)>
                                                ::new();
            _gen_code(min_heap_top,
                        &mut path,
                        &mut huffman_code_bytes);

            let mut out_bytes = Vec::<u8>
                                   ::new();
            let mut out_bit_count = 0;

            for character in text.chars() {
                let (code_bytes, code_bit_count) =
                    huffman_code_bytes.get(&character)
                                      .ok_or("missing huffman code")?;

                for i in 0..*code_bit_count {

                    let bit = (code_bytes[i / 8] >> (7 - i % 8)) & 1 != 0;
                    _push_bit(&mut out_bytes,
                                &mut out_bit_count,
                                                bit);
                }
            }
            Ok((out_bytes,
                out_bit_count,
                huffman_code_bytes))
        }
    }/* pub fn encode */

    pub fn
    decode(
        bytes: &[u8],
        bit_count: usize,
        code_book: &CodeBook,
    ) -> Result<String,
                &'static str>
    {
        if bit_count > bytes.len()
                            .saturating_mul(8)
        {
            return Err("bit count exceeds encoded data length");
        }

        let mut out = String::new();

        #[cfg(debug_assertions)] {
            let reversed_codes: HashMap<&str,
                                        char> =
                code_book.iter()
                         .map(|(&character, code)|
                                    (code.as_str(), character))
                         .collect();
            let mut prefix = String::new();

            for bit_index in 0..bit_count {
                let bit = (bytes[bit_index / 8] >> (7 - bit_index % 8)) & 1;
                prefix.push(if bit == 0 { '0' } else { '1' });

                if let Some(&ch) = reversed_codes.get(prefix.as_str()) {
                    out.push(ch);
                    prefix.clear();
                }
            }

            if !prefix.is_empty() {
                return Err("encoded data ends with an incomplete code");
            }
        }

        #[cfg(not(debug_assertions))] {
            let reversed_codes: HashMap<Vec<bool>, char> =
                code_book.iter()
                         .map(|(&character, (code_bytes,
                                            code_bit_count))| {
                    let bits =
                        (0..*code_bit_count).map(
                            |i|
                            (code_bytes[i / 8] >> (7 - i % 8)) & 1 != 0)
                                            .collect();
                            (bits, character) })
                         .collect();

            let mut prefix = Vec::new();

            for bit_index in 0..bit_count {
                let bit =
                    (bytes[bit_index / 8] >> (7 - bit_index % 8)) & 1 != 0;
                prefix.push(bit);

                if let Some(&character) = reversed_codes.get(&prefix) {
                    out.push(character);
                    prefix.clear();
                }
            }

            if !prefix.is_empty() {
                return Err("encoded data ends with an incomplete code");
            }
        }
        Ok(out)
    }/* pub fn decode */
}/* mod huffman */

#[cfg(test)]
mod
    tests
{
    use crate::huffman;

    fn
    assert_round_trip(
        input: &str
    ) {
        let (bytes,
            bit_count,
            code_book) =
            huffman::encode(input)
                    .unwrap();
        assert_eq!(huffman::decode(&bytes,
                                    bit_count,
                                    &code_book).unwrap(),
                                                    input);
    }

    #[test]
    fn
    encode_huffman_1() {
        let (bytes, bit_count, codes) =
            huffman::encode("aab")
                    .unwrap();
        assert_eq!((bytes, bit_count),
                    (vec![0b1100_0000], 3));
        assert_eq!(codes.len(), 2);
    }

    #[test]
    fn
    encode_huffman_2() {
        let (bytes, bit_count, codes) =
            huffman::encode("abracadabra")
                    .unwrap();
        assert_eq!((bytes, bit_count),
                    (vec![ 0b0111_1001,
                           0b1000_1101,
                           0b0111_1000, ], 23));
        assert_eq!(codes.len(), 5);
    }

    #[test]
    fn
    encode_huffman_3() {
        let (bytes, bit_count, codes) =
            huffman::encode("abcdef")
                    .unwrap();
        assert_eq!((bytes, bit_count),
                    (vec![ 0b1001_0111,
                           0b0111_0001, ], 16));
        assert_eq!(codes.len(), 6);
    }

    #[test]
    fn
    encode_huffman_4() {
        let (bytes, bit_count, codes) =
            huffman::encode("Mississippi go go gophers")
                    .unwrap();
        assert_eq!((bytes, bit_count),
            (vec![ 0b1100_0111,
                   0b0000_1110,
                   0b0001_1110,
                   0b1101_1110,
                   0b1001_1100,
                   0b0100_1110,
                   0b0010_0111,
                   0b0010_1110,
                   0b1011_0011,
                   0b1011_0000, ], 78));
        assert_eq!(codes.len(), 10);
    }

    // edge cases
    #[test]
    fn
    encode_huffman_single_character() {
        let (bytes, bit_count, codes) =
            huffman::encode("aaa")
                    .unwrap();
        assert_eq!((bytes, bit_count),
                    (vec![0], 3));
        assert_eq!(codes.len(), 1);
    }

    #[test]
    fn
    encode_huffman_empty_input() {
        assert!(huffman::encode("")
                        .is_err());
    }


    #[test]
    fn
    decode_huffman_1() {
        assert_round_trip("aab");
    }
    #[test]
    fn decode_huffman_2() {
        assert_round_trip("abracadabra");
    }
    #[test]
    fn decode_huffman_3() {
        assert_round_trip("abcdef");
    }
    #[test]
    fn decode_huffman_4() {
        assert_round_trip("Mississippi go go gophers");
    }

    // edge cases
    #[test]
    fn decode_huffman_single_character() {
        assert_round_trip("aaa");
    }

    #[test]
    fn decode_rejects_excessive_bit_count() {
        let (_, _, code_book) = huffman::encode("aab")
                                        .unwrap();
        assert!(huffman::decode(&[0],
                                9,
                                &code_book)
                        .is_err());
    }
}/* mod tests */

fn
print_usage() {
    println!("usage: huffman encode <in> <out> | huffman decode <in> <out>");
}

fn
main() -> Result<()> {
    let args = env::args()
                   .collect
                  ::<Vec<String>>();

    if args.len() < 3 ||
        args.len() > 4
    {
        print_usage();
        process::exit(1);
    }

    let input_file =
        match fs::exists(args[2].as_str())
    {
        Ok(true) => Path::new(&args[2]),
        Ok(false) => return Err(anyhow!("no such file as '{}'",
                                                    &args[2])),
        Err(e) => return Err(anyhow!("file checking mistake, {}",
                                                              e)),
    };

    let mut output_path: PathBuf = match args.get(3) {
        Some(out) if Path::new(out)
                          .is_dir() => {
            let name = input_file.file_name()
                                 .ok_or_else(||
                                    anyhow!("input path has no file name"))?
                                 .to_os_string();
            Path::new(out)
                 .join(name)
        },
        Some(out) => PathBuf::from(out),
        None => {
            let name = input_file.file_name()
                                 .ok_or_else(||
                                    anyhow!("input path has no file name"))?
                                 .to_os_string();
            input_file.with_file_name(name)
        }
    };

    let mut binding = OpenOptions::new();
    let output_file = binding.create(true)
                             .write(true)
                             .truncate(true);

    if args[1] == "encode" {
        let binding = fs::read(input_file)?;
        let contents =
            std::str
               ::from_utf8(&binding)
                .map_err(|e| anyhow!("utf-8 err, {}",
                                                e))?;

        let (encoded,
            bit_count,
            code_book) =
            huffman::encode(&contents)
                    .map_err(|e| anyhow!("encoding err, {}",
                                                        e))?;

        output_path.as_mut_os_string()
                   .push(".huffman");
        let output_file = output_file.open(&output_path)?;

        #[cfg(debug_assertions)]
        let header_codes = code_book.iter()
                                    .map(|(character, code)|
                                        format!("{:02x}={}",
                                                *character as u8,
                                                    code))
                                    .collect::<Vec<_>>()
                                    .join(",");

        #[cfg(not(debug_assertions))]
            let header_codes =
                code_book.iter()
                         .map(|(character, (byte, bit_count))| {
                            let packed = byte.iter()
                                             .map(|b| format!("{:02x}",
                                                                    b))
                                             .collect::<String>();
                            format!("{:02x}={}:{}",
                                    *character as u8,
                                    packed,
                                    bit_count)
                         })
                         .collect::<Vec<String>>()
                         .join(",");

        let header = format!("huf {} {}\n\n",
                            header_codes,
                                bit_count);

        let mut writer =
            BufWriter::new(output_file);
        writer.write_all(header.as_bytes())?;
        writer.write_all(&encoded)?;

    } else if args[1] == "decode" {
        let contents = fs::read(input_file)?;

        if !contents.starts_with(b"huf ") {
            return Err(anyhow!("{:?} is not a valid huffman file",
                                                        input_file));
        }

        #[cfg(not(debug_assertions))]
        let mut code_book = HashMap::<char,
                                    (Vec<u8>,
                                        usize)>
                                   ::new();

        #[cfg(debug_assertions)]
        let mut code_book = HashMap::<char,
                                    String>
                                   ::new();

        let cursor: usize = contents.windows("\n\n".len())
                                    .position(|w| w == b"\n\n")
                                    .ok_or_else(||
                                        anyhow!("missing header terminator"))?;

        let header_line = std::str
                             ::from_utf8(&contents[..cursor])?;
        let payload = &contents[cursor + "\n\n".len()..] as &[u8];

        let header = header_line[4..].split_whitespace()
                                     .collect::<Vec<&str>>();
        let bit_count = header[1].parse::<usize>()?;

        #[cfg(not(debug_assertions))]
        for entry in header[0].split(',') {
            let (ch, encoded) = entry.split_once('=')
                                     .ok_or_else(||
                                        anyhow!("invalid entry"))?;
            let (packed, local_bit_count) = encoded.split_once(':')
                                                   .ok_or_else(||
                                                        anyhow!("invalid entry"))?;

            let character = u8::from_str_radix(ch, 16)? as char;
            let bytes = packed.as_bytes()
                              .chunks_exact(2)
                              .map(|pair| {
                                        let hex = std::str
                                                     ::from_utf8(pair)?;
                                        Ok(u8::from_str_radix(hex, 16)?)
                                    })
                              .collect::<Result<Vec<u8>>>()?;

            let bit_count = local_bit_count.parse::<usize>()?;

            code_book.insert(character,
                            (bytes.clone(),
                            bit_count));
        } /* for (entry parsing) */

        #[cfg(debug_assertions)]
        for entry in header[0].split(',') {
            let (ch, encoded) = entry.split_once('=')
                                     .ok_or_else(||
                                        anyhow!("invalid entry"))?;
            let character = u8::from_str_radix(ch, 16)? as char;
            code_book.insert(character, encoded.to_string());
        }

        let decoded = huffman::decode(&payload,
                                        bit_count,
                                        &code_book)
                              .map_err(|e|
                                    anyhow!("decoding err, {}",
                                                            e))?;
        let output_file = output_file.open(&output_path)?;
        let mut writer =
            BufWriter::new(output_file);
        writer.write_all(decoded.as_bytes())?;
    } else {
        return Err(anyhow!("expected 'encode' | 'decode', got '{}'",
                                                            &args[1]));
    }

    Ok(())
}/* fn main */
