use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Generators+DHParametersHelper")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Generators", "DHParametersHelper", feature = "Org+BouncyCastle+Crypto+Generators+DHParametersHelper")]
    class DHParametersHelper: __il::Il2CppObject {
        methods {
            static fn ConstructBigPrimeProducts(primeProducts: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            static fn GenerateSafePrimes(_cordl_size: i32, certainty: i32, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            ctor fn New();
            static fn SelectGenerator(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor() = ".ctor";
        }
    }
}
