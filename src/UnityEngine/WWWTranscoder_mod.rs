use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WWWTranscoder")]
cordl_type! {
    #[il2cpp("UnityEngine", "WWWTranscoder", feature = "UnityEngine+WWWTranscoder")]
    class WWWTranscoder: __il::Il2CppObject {
        methods {
            static fn ByteSubArrayEquals(array: __il::Gc<__il::Il2CppArray<u8>>, index: i32, comperand: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn Decode(input: __il::Gc<__il::Il2CppArray<u8>>, escapeChar: u8, space: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Hex2Byte(b: __il::Gc<__il::Il2CppArray<u8>>, offset: i32) -> u8;
            static fn URLDecode(toEncode: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
