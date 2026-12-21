use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+Srp+Srp6Utilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.Srp", "Srp6Utilities", feature = "Org+BouncyCastle+Crypto+Agreement+Srp+Srp6Utilities")]
    class Srp6Utilities: __il::Il2CppObject {
        methods {
            static fn CalculateK(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateKey(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, S: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateM1(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, A: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, B: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, S: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateM2(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, A: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, M1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, S: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateU(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, A: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, B: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn CalculateX(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, salt: __il::Gc<__il::Il2CppArray<u8>>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn GeneratePrivateValue(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn GetPadded(n: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, length: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn HashPaddedPair(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn HashPaddedTriplet(digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, n3: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            ctor fn New();
            static fn ValidatePublicValue(N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor() = ".ctor";
        }
    }
}
