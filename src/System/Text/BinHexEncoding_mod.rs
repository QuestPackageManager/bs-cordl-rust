use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+BinHexEncoding")]
cordl_type! {
    #[il2cpp("System.Text", "BinHexEncoding", feature = "System+Text+BinHexEncoding")]
    class BinHexEncoding: crate::System::Text::Encoding {
        methods {
            virtual(12) fn GetByteCount(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32;
            virtual(17) fn GetBytes(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32;
            virtual(22) fn GetCharCount(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(26) fn GetChars(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32;
            virtual(33) fn GetMaxByteCount(charCount: i32) -> i32;
            virtual(34) fn GetMaxCharCount(byteCount: i32) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
