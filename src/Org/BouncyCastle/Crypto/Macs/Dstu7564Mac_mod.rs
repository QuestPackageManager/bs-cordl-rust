use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Macs+Dstu7564Mac")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Macs", "Dstu7564Mac", feature = "Org+BouncyCastle+Crypto+Macs+Dstu7564Mac")]
    class Dstu7564Mac: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IMac,
        }
        fields {
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Digests::Dstu7564Digest>,
            pub macSize: i32,
            pub inputLength: u64,
            pub paddedKey: __il::Gc<__il::Il2CppArray<u8>>,
            pub invertedKey: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn BlockUpdate(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, len: i32);
            inst fn DoFinal(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32) -> i32;
            inst fn GetMacSize() -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New(macSizeBits: i32);
            inst fn Pad();
            inst fn PadKey(input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Reset();
            inst fn Update(input: u8);
            inst fn _ctor(macSizeBits: i32) = ".ctor";
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
