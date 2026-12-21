use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UriHelper")]
cordl_type! {
    #[il2cpp("System", "UriHelper", feature = "System+UriHelper")]
    class UriHelper: __il::Il2CppObject {
        methods {
            static fn EnsureDestinationSize(pStr: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppArray<char>>, currentInputPos: i32, charsToAdd: i16, minReallocateChars: i16, destPos: __il::ByRefMut<i32>, prevInputPos: i32) -> __il::Gc<__il::Il2CppArray<char>>;
            static fn EscapeAsciiChar(ch: char, to: __il::Gc<__il::Il2CppArray<char>>, pos: __il::ByRefMut<i32>);
            static fn EscapeString(input: __il::Gc<__il::Il2CppString>, start: i32, end: i32, dest: __il::Gc<__il::Il2CppArray<char>>, destPos: __il::ByRefMut<i32>, isUriString: bool, force1: char, force2: char, rsvd: char) -> __il::Gc<__il::Il2CppArray<char>>;
            static fn EscapedAscii(digit: char, next: char) -> char;
            static fn Is3986Unreserved(c: char) -> bool;
            static fn IsNotSafeForUnescape(ch: char) -> bool;
            static fn IsReservedUnreservedOrHash(c: char) -> bool;
            static fn IsUnreserved(c: char) -> bool;
            static fn MatchUTF8Sequence(pDest: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppArray<char>>, destOffset: __il::ByRefMut<i32>, unescapedChars: __il::Gc<__il::Il2CppArray<char>>, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteCount: i32, isQuery: bool, iriParsing: bool);
            static fn TestForSubPath(pMe: __il::Gc<__il::Il2CppObject>, meLength: u16, pShe: __il::Gc<__il::Il2CppObject>, sheLength: u16, ignoreCase: bool) -> bool;
            static fn UnescapeString_Il2CppObject1(pStr: __il::Gc<__il::Il2CppObject>, start: i32, end: i32, dest: __il::Gc<__il::Il2CppArray<char>>, destPosition: __il::ByRefMut<i32>, rsvd1: char, rsvd2: char, rsvd3: char, unescapeMode: crate::System::UnescapeMode, syntax: __il::Gc<crate::System::UriParser>, isQuery: bool) -> __il::Gc<__il::Il2CppArray<char>> = "UnescapeString";
            static fn UnescapeString_Il2CppString0(input: __il::Gc<__il::Il2CppString>, start: i32, end: i32, dest: __il::Gc<__il::Il2CppArray<char>>, destPosition: __il::ByRefMut<i32>, rsvd1: char, rsvd2: char, rsvd3: char, unescapeMode: crate::System::UnescapeMode, syntax: __il::Gc<crate::System::UriParser>, isQuery: bool) -> __il::Gc<__il::Il2CppArray<char>> = "UnescapeString";
        }
    }
}
