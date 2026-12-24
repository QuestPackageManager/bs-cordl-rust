use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Encoders+ITranslator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Encoders", "ITranslator", feature = "Org+BouncyCastle+Utilities+Encoders+ITranslator")]
    interface ITranslator, contract = ITranslator_Methods {
        methods {
            virtual(3) fn Decode(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(1) fn Encode(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            virtual(2) fn GetDecodedBlockSize() -> i32;
            virtual(0) fn GetEncodedBlockSize() -> i32;
        }
    }
}
