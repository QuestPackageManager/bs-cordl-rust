use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+ElGamalEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "ElGamalEngine", feature = "Org+BouncyCastle+Crypto+Engines+ElGamalEngine")]
    class ElGamalEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher,
        }
        fields {
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ElGamalKeyParameters>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub forEncryption: bool,
            pub bitSize: i32,
        }
        methods {
            virtual(11) fn GetInputBlockSize() -> i32;
            virtual(12) fn GetOutputBlockSize() -> i32;
            virtual(10) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(13) fn ProcessBlock(input: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
