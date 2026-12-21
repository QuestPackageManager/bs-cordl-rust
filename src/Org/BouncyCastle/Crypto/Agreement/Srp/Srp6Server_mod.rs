use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+Srp+Srp6Server")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.Srp", "Srp6Server", feature = "Org+BouncyCastle+Crypto+Agreement+Srp+Srp6Server")]
    class Srp6Server: __il::Il2CppObject {
        fields {
            pub N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub v: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub A: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub privB: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub pubB: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub u: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub S: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub M1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub M2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub Key: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            inst fn CalculateS() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(7) fn CalculateSecret(clientA: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(10) fn CalculateServerEvidenceMessage() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(11) fn CalculateSessionKey() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn GenerateServerCredentials() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(4) fn Init_BigInteger_BigInteger_IDigest_SecureRandom0(N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, v: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "Init";
            virtual(5) fn Init_Srp6GroupParameters_IDigest_SecureRandom1(group: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>, v: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "Init";
            ctor fn New();
            virtual(8) fn SelectPrivateValue() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(9) fn VerifyClientEvidenceMessage(clientM1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
