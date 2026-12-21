use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+KdfDoublePipelineIterationBytesGenerator"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "KdfDoublePipelineIterationBytesGenerator", feature = "Org+BouncyCastle+Crypto+Generators+KdfDoublePipelineIterationBytesGenerator")]
    class KdfDoublePipelineIterationBytesGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationFunction,
            crate::Org::BouncyCastle::Crypto::IMacDerivationFunction,
        }
        fields {
            pub prf: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>,
            pub h: i32,
            pub fixedInputData: __il::Gc<__il::Il2CppArray<u8>>,
            pub maxSizeExcl: i32,
            pub ios: __il::Gc<__il::Il2CppArray<u8>>,
            pub useCounter: bool,
            pub generatedBytes: i32,
            pub a: __il::Gc<__il::Il2CppArray<u8>>,
            pub k: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn GenerateBytes(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, length: i32) -> i32;
            inst fn GetMac() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationParameters>);
            ctor fn New(prf: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>);
            inst fn _ctor(prf: __il::Gc<crate::Org::BouncyCastle::Crypto::IMac>) = ".ctor";
            inst fn generateNext();
            inst fn get_Digest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
        }
    }
}
