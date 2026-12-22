use crate::v3::YSString;
use crate::v3::algorithm::element::CodePoint;
use std::cmp::Ordering;

fn contains(str: YSString, needle: YSString) -> bool {
    false
}

#[inline]
fn direct_contains<A: CodePoint, B: CodePoint>(str: &[A], needle: &[B]) -> bool {
    let mut i = 0;

    //TODO: use SSE4.2 or AVX for this
    while i < str.len() - needle.len() + 1 {
        let mut j = 0;

        while j < needle.len() {
            if str[i + j].cmp(needle[j]) != Ordering::Equal {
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
