use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UriHelper")]
cordl_type! {
    #[il2cpp("System", "UriHelper", feature = "System+UriHelper")]
    class UriHelper: __il::Il2CppObject {
        methods {
            static fn EnsureDestinationSize(pStr: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, currentInputPos: i32, charsToAdd: i16, minReallocateChars: i16, destPos: __il::ByRefMut<i32>, prevInputPos: i32) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            static fn EscapeAsciiChar(ch: __il::Il2CppChar, to: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, pos: __il::ByRefMut<i32>);
            static fn EscapeString(input: __il::Gc<__il::Il2CppString>, start: i32, end: i32, dest: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, destPos: __il::ByRefMut<i32>, isUriString: bool, force1: __il::Il2CppChar, force2: __il::Il2CppChar, rsvd: __il::Il2CppChar) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            static fn EscapedAscii(digit: __il::Il2CppChar, next: __il::Il2CppChar) -> __il::Il2CppChar;
            static fn Is3986Unreserved(c: __il::Il2CppChar) -> bool;
            static fn IsNotSafeForUnescape(ch: __il::Il2CppChar) -> bool;
            static fn IsReservedUnreservedOrHash(c: __il::Il2CppChar) -> bool;
            static fn IsUnreserved(c: __il::Il2CppChar) -> bool;
            static fn MatchUTF8Sequence(pDest: __il::Gc<__il::Il2CppObject>, dest: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, destOffset: __il::ByRefMut<i32>, unescapedChars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteCount: i32, isQuery: bool, iriParsing: bool);
            static fn TestForSubPath(pMe: __il::Gc<__il::Il2CppObject>, meLength: u16, pShe: __il::Gc<__il::Il2CppObject>, sheLength: u16, ignoreCase: bool) -> bool;
            static fn UnescapeString_Il2CppObject1(pStr: __il::Gc<__il::Il2CppObject>, start: i32, end: i32, dest: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, destPosition: __il::ByRefMut<i32>, rsvd1: __il::Il2CppChar, rsvd2: __il::Il2CppChar, rsvd3: __il::Il2CppChar, unescapeMode: crate::System::UnescapeMode, syntax: __il::Gc<crate::System::UriParser>, isQuery: bool) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>> = "UnescapeString";
            static fn UnescapeString_Il2CppString0(input: __il::Gc<__il::Il2CppString>, start: i32, end: i32, dest: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, destPosition: __il::ByRefMut<i32>, rsvd1: __il::Il2CppChar, rsvd2: __il::Il2CppChar, rsvd3: __il::Il2CppChar, unescapeMode: crate::System::UnescapeMode, syntax: __il::Gc<crate::System::UriParser>, isQuery: bool) -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>> = "UnescapeString";
        }
    }
}
