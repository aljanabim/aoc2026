pub(super) fn min_instruction_fast(input: &str) -> i64 {
    let max_length = input.len();

    let mut store: Vec<Option<u8>> = Vec::with_capacity(max_length);
    for l in 1..=max_length {
        store.clear();
        store.resize(l, None);
        let mut collides = false;
        for (p, b) in input.bytes().enumerate() {
            if b == b'?' {
                continue;
            }
            match store[p % l] {
                None => store[p % l] = Some(b),
                Some(v) => {
                    if v != b {
                        collides = true;
                        break;
                    }
                }
            }
        }

        if !collides {
            return l as i64;
        }
    }
    0
}
