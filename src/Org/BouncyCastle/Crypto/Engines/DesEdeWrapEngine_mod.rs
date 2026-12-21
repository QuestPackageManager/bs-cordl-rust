use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+DesEdeWrapEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "DesEdeWrapEngine", feature = "Org+BouncyCastle+Crypto+Engines+DesEdeWrapEngine")]
    class DesEdeWrapEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IWrapper,
        }
        fields {
            pub engine: __il::Gc<crate::Org::BouncyCastle::Crypto::Modes::CbcBlockCipher>,
            pub param: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>,
            pub paramPlusIV: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ParametersWithIV>,
            pub iv: __il::Gc<__il::Il2CppArray<u8>>,
            pub forWrapping: bool,
            pub sha1: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub digest: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn CalculateCmsKeyChecksum(key: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn CheckCmsKeyChecksum(key: __il::Gc<__il::Il2CppArray<u8>>, checksum: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            virtual(8) fn Init(forWrapping: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(11) fn Unwrap(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn Wrap(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            static fn reverse(bs: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
