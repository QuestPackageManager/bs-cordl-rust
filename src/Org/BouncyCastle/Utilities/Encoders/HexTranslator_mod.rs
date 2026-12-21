use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Encoders+HexTranslator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Encoders", "HexTranslator", feature = "Org+BouncyCastle+Utilities+Encoders+HexTranslator")]
    class HexTranslator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Utilities::Encoders::ITranslator,
        }
        methods {
            inst fn Decode(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn Encode(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetDecodedBlockSize() -> i32;
            inst fn GetEncodedBlockSize() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
