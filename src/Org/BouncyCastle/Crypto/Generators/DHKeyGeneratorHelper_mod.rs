use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+DHKeyGeneratorHelper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "DHKeyGeneratorHelper", feature = "Org+BouncyCastle+Crypto+Generators+DHKeyGeneratorHelper")]
    class DHKeyGeneratorHelper: __il::Il2CppObject {
        methods {
            inst fn CalculatePrivate(dhParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn CalculatePublic(dhParams: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHParameters>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
