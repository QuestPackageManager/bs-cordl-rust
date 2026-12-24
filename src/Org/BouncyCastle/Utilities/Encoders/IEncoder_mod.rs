use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Encoders+IEncoder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Encoders", "IEncoder", feature = "Org+BouncyCastle+Utilities+Encoders+IEncoder")]
    interface IEncoder, contract = IEncoder_Methods {
        methods {
            virtual(1) fn Decode(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32, outStream: __il::Gc<crate::System::IO::Stream>) -> i32;
            virtual(2) fn DecodeString(data: __il::Gc<__il::Il2CppString>, outStream: __il::Gc<crate::System::IO::Stream>) -> i32;
            virtual(0) fn Encode(data: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32, outStream: __il::Gc<crate::System::IO::Stream>) -> i32;
        }
    }
}
