use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+Base64Encoding")]
cordl_type! {
    #[il2cpp("System.Text", "Base64Encoding", feature = "System+Text+Base64Encoding")]
    class Base64Encoding: crate::System::Text::Encoding {
        methods {
            virtual(12) fn GetByteCount(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, index: i32, count: i32) -> i32;
            virtual(17) fn GetBytes_Il2CppArray_i32_i32_Il2CppArray_i32_0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32 = "GetBytes";
            virtual(41) fn GetBytes_Il2CppArray_i32_i32_Il2CppArray_i32_1(chars: __il::Gc<__il::Il2CppArray<u8>>, charIndex: i32, charCount: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32) -> i32 = "GetBytes";
            virtual(22) fn GetCharCount(bytes: __il::Gc<__il::Il2CppArray<u8>>, index: i32, count: i32) -> i32;
            virtual(26) fn GetChars_Il2CppArray_i32_i32_Il2CppArray_i32_0(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, charIndex: i32) -> i32 = "GetChars";
            inst fn GetChars_Il2CppArray_i32_i32_Il2CppArray_i32_1(bytes: __il::Gc<__il::Il2CppArray<u8>>, byteIndex: i32, byteCount: i32, chars: __il::Gc<__il::Il2CppArray<u8>>, charIndex: i32) -> i32 = "GetChars";
            virtual(33) fn GetMaxByteCount(charCount: i32) -> i32;
            virtual(34) fn GetMaxCharCount(byteCount: i32) -> i32;
            inst fn IsValidLeadBytes(v1: i32, v2: i32, v3: i32, v4: i32) -> bool;
            inst fn IsValidTailBytes(v3: i32, v4: i32) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
