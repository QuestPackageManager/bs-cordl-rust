use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+SafeAsciiDecoder")]
cordl_type! {
    #[il2cpp("System.Xml", "SafeAsciiDecoder", feature = "System+Xml+SafeAsciiDecoder")]
    class SafeAsciiDecoder: crate::System::Text::Decoder {
        methods {
            virtual(12) fn Convert(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, flush: bool, bytesUsed: __il::ByRefMut<i32>, charsUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>);
            virtual(5) fn GetCharCount(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(8) fn GetChars(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
