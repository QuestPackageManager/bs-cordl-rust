use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+HkdfBytesGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "HkdfBytesGenerator", feature = "Org+BouncyCastle+Crypto+Generators+HkdfBytesGenerator")]
    class HkdfBytesGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IDerivationFunction,
        }
        fields {
            pub hMacHash: __il::Gc<crate::Org::BouncyCastle::Crypto::Macs::HMac>,
            pub hashLen: i32,
            pub info: __il::Gc<__il::Il2CppArray<u8>>,
            pub currentT: __il::Gc<__il::Il2CppArray<u8>>,
            pub generatedBytes: i32,
        }
        methods {
            inst fn ExpandNext();
            inst fn Extract(salt: __il::Gc<__il::Il2CppArray<u8>>, ikm: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>;
            virtual(9) fn GenerateBytes(output: __il::Gc<__il::Il2CppArray<u8>>, outOff: i32, len: i32) -> i32;
            virtual(7) fn Init(parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationParameters>);
            ctor fn New(hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>);
            inst fn _ctor(hash: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = ".ctor";
            virtual(8) fn get_Digest() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>;
        }
    }
}
