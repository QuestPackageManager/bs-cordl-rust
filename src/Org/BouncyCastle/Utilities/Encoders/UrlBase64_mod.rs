use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Encoders+UrlBase64")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Encoders", "UrlBase64", feature = "Org+BouncyCastle+Utilities+Encoders+UrlBase64")]
    class UrlBase64: __il::Il2CppObject {
        methods {
            static fn Decode_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Decode";
            static fn Decode_Il2CppArray_Stream1(data: __il::Gc<__il::Il2CppArray<u8>>, outStr: __il::Gc<crate::System::IO::Stream>) -> i32 = "Decode";
            static fn Decode_Il2CppString2(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "Decode";
            static fn Decode_Il2CppString_Stream3(data: __il::Gc<__il::Il2CppString>, outStr: __il::Gc<crate::System::IO::Stream>) -> i32 = "Decode";
            static fn Encode_Il2CppArray0(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>> = "Encode";
            static fn Encode_Stream1(data: __il::Gc<__il::Il2CppArray<u8>>, outStr: __il::Gc<crate::System::IO::Stream>) -> i32 = "Encode";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
