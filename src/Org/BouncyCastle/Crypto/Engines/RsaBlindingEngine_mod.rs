use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+RsaBlindingEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "RsaBlindingEngine", feature = "Org+BouncyCastle+Crypto+Engines+RsaBlindingEngine")]
    class RsaBlindingEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher,
        }
        fields {
            pub core: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>,
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::RsaKeyParameters>,
            pub blindingFactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub forEncryption: bool,
        }
        methods {
            inst fn BlindMessage(msg: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(11) fn GetInputBlockSize() -> i32;
            virtual(12) fn GetOutputBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, param: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_0();
            ctor fn New_IRsa1(rsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>);
            virtual(13) fn ProcessBlock(inBuf: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn UnblindMessage(blindedMsg: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IRsa1(rsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>) = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
