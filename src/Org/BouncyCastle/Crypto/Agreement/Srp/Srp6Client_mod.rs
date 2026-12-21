use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+Srp+Srp6Client")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.Srp", "Srp6Client", feature = "Org+BouncyCastle+Crypto+Agreement+Srp+Srp6Client")]
    class Srp6Client: __il::Il2CppObject {
        fields {
            pub N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub privA: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub pubA: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub B: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub u: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub S: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub M1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub M2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub Key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            virtual(9) fn CalculateClientEvidenceMessage() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn CalculateS() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(7) fn CalculateSecret(serverB: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(11) fn CalculateSessionKey() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn GenerateClientCredentials(salt: __il::Gc<__il::Il2CppArray<u8>>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(4) fn Init_BigInteger_BigInteger_IDigest_SecureRandom0(N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "Init";
            virtual(5) fn Init_Srp6GroupParameters_IDigest_SecureRandom1(group: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "Init";
            ctor fn New();
            virtual(8) fn SelectPrivateValue() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(10) fn VerifyServerEvidenceMessage(serverM2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
