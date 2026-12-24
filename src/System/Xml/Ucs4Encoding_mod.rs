use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Ucs4Encoding")]
cordl_type! {
    #[il2cpp("System.Xml", "Ucs4Encoding", feature = "System+Xml+Ucs4Encoding")]
    class Ucs4Encoding: crate::System::Text::Encoding {
        fields {
            pub ucs4Decoder: __il::Gc<crate::System::Xml::Ucs4Decoder>,
        }
        methods {
            virtual(12) fn GetByteCount(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32;
            virtual(17) fn GetBytes_Il2CppArray_i32_i32_Il2CppArray_i32_1(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32 = "GetBytes";
            virtual(18) fn GetBytes_Il2CppString0(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetBytes";
            virtual(22) fn GetCharCount(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(26) fn GetChars(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32;
            virtual(31) fn GetDecoder() -> __il::Gc<crate::System::Text::Decoder>;
            virtual(32) fn GetEncoder() -> __il::Gc<crate::System::Text::Encoder>;
            virtual(33) fn GetMaxByteCount(charCount: i32) -> i32;
            virtual(34) fn GetMaxCharCount(byteCount: i32) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(30) fn get_CodePage() -> i32;
            static fn get_UCS4_2143() -> __il::Gc<crate::System::Text::Encoding>;
            static fn get_UCS4_3412() -> __il::Gc<crate::System::Text::Encoding>;
            static fn get_UCS4_Bigendian() -> __il::Gc<crate::System::Text::Encoding>;
            static fn get_UCS4_Littleendian() -> __il::Gc<crate::System::Text::Encoding>;
            virtual(9) fn get_WebName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
