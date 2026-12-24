use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+UTF16Decoder")]
cordl_type! {
    #[il2cpp("System.Xml", "UTF16Decoder", feature = "System+Xml+UTF16Decoder")]
    class UTF16Decoder: crate::System::Text::Decoder {
        fields {
            pub bigEndian: bool,
            pub lastByte: i32,
        }
        methods {
            virtual(12) fn Convert(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, flush: bool, bytesUsed: __il::ByRefMut<i32>, charsUsed: __il::ByRefMut<i32>, completed: __il::ByRefMut<bool>);
            virtual(5) fn GetCharCount_Il2CppArray_i32_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32 = "GetCharCount";
            virtual(6) fn GetCharCount__cordl_bool1(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32, flush: bool) -> i32 = "GetCharCount";
            virtual(8) fn GetChars(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32;
            ctor fn New(bigEndian: bool);
            inst fn _ctor(bigEndian: bool) = ".ctor";
        }
    }
}
