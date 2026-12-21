use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Encoders+Hex")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Encoders", "Hex", feature = "Org+BouncyCastle+Utilities+Encoders+Hex")]
    class Hex: __il::Il2CppObject {
        methods {
            static fn DecodeStrict_Il2CppString0(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "DecodeStrict";
            static fn DecodeStrict_i32_i32_1(str: __il::Gc<__il::Il2CppString>, off: i32, len: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "DecodeStrict";
            static fn Decode_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Decode";
            static fn Decode_Il2CppString1(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "Decode";
            static fn Decode_Il2CppString_Stream2(data: __il::Gc<__il::Il2CppString>, outStream: __il::Gc<crate::System::IO::Stream>) -> i32 = "Decode";
            static fn Encode_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Encode";
            static fn Encode_Stream2(data: __il::Gc<__il::Il2CppArray<u8>>, outStream: __il::Gc<crate::System::IO::Stream>) -> i32 = "Encode";
            static fn Encode_i32_i32_1(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>> = "Encode";
            static fn Encode_i32_i32_Stream3(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32, outStream: __il::Gc<crate::System::IO::Stream>) -> i32 = "Encode";
            ctor fn New();
            static fn ToHexString_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString> = "ToHexString";
            static fn ToHexString_i32_i32_1(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "ToHexString";
            inst fn _ctor() = ".ctor";
        }
    }
}
