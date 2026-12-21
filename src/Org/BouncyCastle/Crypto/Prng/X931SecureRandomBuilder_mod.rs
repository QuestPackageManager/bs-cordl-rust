use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Prng+X931SecureRandomBuilder")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Prng", "X931SecureRandomBuilder", feature = "Org+BouncyCastle+Crypto+Prng+X931SecureRandomBuilder")]
    class X931SecureRandomBuilder: __il::Il2CppObject {
        fields {
            pub mRandom: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub mEntropySourceProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySourceProvider>,
            pub mDateTimeVector: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            inst fn Build(engine: __il::Gc<crate::Org::BouncyCastle::Crypto::IBlockCipher>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::KeyParameter>, predictionResistant: bool) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::X931SecureRandom>;
            ctor fn New_0();
            ctor fn New_IEntropySourceProvider2(entropySourceProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySourceProvider>);
            ctor fn New_SecureRandom__cordl_bool1(entropySource: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, predictionResistant: bool);
            inst fn SetDateTimeVector(dateTimeVector: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Prng::X931SecureRandomBuilder>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_IEntropySourceProvider2(entropySourceProvider: __il::Gc<crate::Org::BouncyCastle::Crypto::IEntropySourceProvider>) = ".ctor";
            inst fn _ctor_SecureRandom__cordl_bool1(entropySource: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, predictionResistant: bool) = ".ctor";
        }
    }
}
