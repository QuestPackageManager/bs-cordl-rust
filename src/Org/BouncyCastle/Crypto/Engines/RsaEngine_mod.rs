use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+RsaEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "RsaEngine", feature = "Org+BouncyCastle+Crypto+Engines+RsaEngine")]
    class RsaEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher,
        }
        fields {
            pub core: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>,
        }
        methods {
            virtual(11) fn GetInputBlockSize() -> i32;
            virtual(12) fn GetOutputBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New_0();
            ctor fn New_IRsa1(rsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>);
            virtual(13) fn ProcessBlock(inBuf: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, inLen: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IRsa1(rsa: __il::Gc<crate::Org::BouncyCastle::Crypto::IRsa>) = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
