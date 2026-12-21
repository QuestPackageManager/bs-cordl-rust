use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+Mgf1BytesGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "Mgf1BytesGenerator", feature = "Org+BouncyCastle+Crypto+Generators+Mgf1BytesGenerator")]
    class Mgf1BytesGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationFunction,
        }
        fields {
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub seed: __il::Gc<__il::Il2CppArray<u8>>,
            pub hLen: i32,
        }
        methods {
            inst fn GenerateBytes(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, length: i32) -> i32;
            inst fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationParameters>);
            inst fn ItoOSP(i: i32, sp: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn _ctor(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            inst fn get_Digest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
        }
    }
}
