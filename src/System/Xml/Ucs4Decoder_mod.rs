use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Ucs4Decoder")]
cordl_type! {
    #[il2cpp("System.Xml", "Ucs4Decoder", feature = "System+Xml+Ucs4Decoder")]
    class Ucs4Decoder: crate::System::Text::Decoder, contract = Ucs4Decoder_Methods {
        fields {
            pub lastBytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub lastBytesCount: i32,
        }
        methods {
            virtual(12) fn Convert(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, flush: bool, bytesUsed: __il::ByRefMut<i32>, charsUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>);
            virtual(5) fn GetCharCount(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(8) fn GetChars(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32;
            abstract(14) fn GetFullChars(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32;
            ctor fn New();
            inst fn Ucs4ToUTF16(code: u32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
