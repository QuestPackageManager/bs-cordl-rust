use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Encoders+BufferedEncoder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities.Encoders", "BufferedEncoder", feature = "Org+BouncyCastle+Utilities+Encoders+BufferedEncoder")]
    class BufferedEncoder: __il::Il2CppObject {
        fields {
            pub Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub bufOff: i32,
            pub translator: __il::Gc<crate::Org::BouncyCastle::Utilities::Encoders::ITranslator>,
        }
        methods {
            ctor fn New(translator: __il::Gc<crate::Org::BouncyCastle::Utilities::Encoders::ITranslator>, bufferSize: i32);
            inst fn ProcessByte(input: u8, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn ProcessBytes(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32, outBytes: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn _ctor(translator: __il::Gc<crate::Org::BouncyCastle::Utilities::Encoders::ITranslator>, bufferSize: i32) = ".ctor";
        }
    }
}
