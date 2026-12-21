use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Encoders+Base64")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Encoders", "Base64", feature = "Org+BouncyCastle+Utilities+Encoders+Base64")]
    class Base64: __il::Il2CppObject {
        methods {
            static fn Decode_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Decode";
            static fn Decode_Il2CppString1(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "Decode";
            static fn Decode_Il2CppString_Stream2(data: __il::Gc<__il::Il2CppString>, outStream: __il::Gc<crate::System::IO::Stream>) -> i32 = "Decode";
            static fn Encode_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Encode";
            static fn Encode_Stream2(data: __il::Gc<__il::Il2CppArray<u8>>, outStream: __il::Gc<crate::System::IO::Stream>) -> i32 = "Encode";
            static fn Encode_i32_i32_1(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "Encode";
            static fn Encode_i32_i32_Stream3(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32, outStream: __il::Gc<crate::System::IO::Stream>) -> i32 = "Encode";
            ctor fn New();
            static fn ToBase64String_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString> = "ToBase64String";
            static fn ToBase64String_i32_i32_1(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "ToBase64String";
            inst fn _ctor() = ".ctor";
        }
    }
}
