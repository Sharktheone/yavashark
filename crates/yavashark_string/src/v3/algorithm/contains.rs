use crate::v3::YSString;

fn contains(str: YSString, needle: YSString) -> bool {
    false
}



const fn ll_contains(str: &[u8], needle: &[u8]) -> bool {
    let mut i = 0;

    //TODO: use SSE4.2 or AVX for this
    while i < str.len() - needle.len() + 1 {
        let mut j = 0;

        while j < needle.len() {
            if str[i + j] != needle[j] {
                break;
            }

            j += 1;
        }

        if j == needle.len() {
            return true;
        }

        i += 1;
    }

    false
}

const fn ww_contains(str: &[u16], needle: &[u16]) -> bool {
    let mut i = 0;

    //TODO: use SSE4.2 or AVX for this
    while i < str.len() - needle.len() + 1 {
        let mut j = 0;

        while j < needle.len() {
            if str[i + j] != needle[j] {
                break;
            }

            j += 1;
        }

        if j == needle.len() {
            return true;
        }

        i += 1;
    }

    false
}
const fn lw_contains(str: &[u8], needle: &[u16]) -> bool {
    let mut i = 0;

    //TODO: use SSE4.2 or AVX for this
    while i < str.len() - needle.len() + 1 {
        let mut j = 0;

        while j < needle.len() {
            if str[i + j] as u16 != needle[j] {
                break;
            }

            j += 1;
        }

        if j == needle.len() {
            return true;
        }

        i += 1;
    }

    false
}

const fn wl_contains(str: &[u16], needle: &[u8]) -> bool {
    let mut i = 0;

    //TODO: use SSE4.2 or AVX for this
    while i < str.len() - needle.len() + 1 {
        let mut j = 0;

        while j < needle.len() {
            if str[i + j] != needle[j] as u16 {
                break;
            }

            j += 1;
        }

        if j == needle.len() {
            return true;
        }

        i += 1;
    }

    false
}
