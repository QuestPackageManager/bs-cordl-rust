use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Engines+NaccacheSternEngine")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Engines", "NaccacheSternEngine", feature = "Org+BouncyCastle+Crypto+Engines+NaccacheSternEngine")]
    class NaccacheSternEngine: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IAsymmetricBlockCipher,
        }
        fields {
            pub forEncryption: bool,
            pub key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::NaccacheSternKeyParameters>,
            pub lookup: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::IList>>>,
        }
        methods {
            virtual(15) fn AddCryptedBlocks(block1: __il::Gc<__il::Il2CppArray<u8>>, block2: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(14) fn Encrypt(plain: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(11) fn GetInputBlockSize() -> i32;
            virtual(12) fn GetOutputBlockSize() -> i32;
            virtual(9) fn Init(forEncryption: bool, parameters: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>);
            ctor fn New();
            virtual(13) fn ProcessBlock(inBytes: __il::Gc<__il::Il2CppArray<u8>>, inOff: i32, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(16) fn ProcessData(data: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor() = ".ctor";
            static fn chineseRemainder(congruences: __il::Gc<crate::System::Collections::IList>, primes: __il::Gc<crate::System::Collections::IList>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_AlgorithmName() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn set_Debug(value: bool);
        }
    }
}
