use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+RsaBlindedEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "RsaBlindedEngine", feature = "Org+BouncyCastle+Crypto+Engines+RsaBlindedEngine")]
    class RsaBlindedEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher,
        }
        fields {
            pub core: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>,
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            virtual(11) fn GetInputBlockSize() -> i32;
            virtual(12) fn GetOutputBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, param: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_0();
            ctor fn New_IRsa1(rsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>);
            virtual(13) fn ProcessBlock(inBuf: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IRsa1(rsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>) = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
