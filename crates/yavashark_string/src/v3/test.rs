use crate::v3::header::Type;
use crate::v3::YSString;

#[test]
fn creation() {
    let str1 = YSString::latin1(b"Hello, world!").unwrap();
    assert_eq!(str1.ty(), Type::Latin1);
    assert_eq!(str1.len(), 13);
    
    let str2 = YSString::wtf16(&[0x0048, 0x0065, 0x006C, 0x006C, 0x006F]).unwrap();
    assert_eq!(str2.ty(), Type::Wtf16);
    assert_eq!(str2.len(), 5);
    
    let str3 = YSString::concat(str1, str2).unwrap();
    assert_eq!(str3.ty(), Type::Rope);
    assert_eq!(str3.len(), 18);
    
    let str4 = YSString::slice(str3, 7..12).unwrap();
    assert_eq!(str4.ty(), Type::Slice);
    assert_eq!(str4.len(), 5);
}