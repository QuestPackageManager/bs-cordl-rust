use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+Srp+Srp6VerifierGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement.Srp", "Srp6VerifierGenerator", feature = "Org+BouncyCastle+Crypto+Agreement+Srp+Srp6VerifierGenerator")]
    class Srp6VerifierGenerator: __il::Il2CppObject {
        fields {
            pub N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
        }
        methods {
            virtual(6) fn GenerateVerifier(salt: __il::Gc<__il::Il2CppArray<u8>>, identity: __il::Gc<__il::Il2CppArray<u8>>, password: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(4) fn Init_BigInteger_BigInteger_IDigest0(N: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = "Init";
            virtual(5) fn Init_Srp6GroupParameters_IDigest1(group: __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::Srp6GroupParameters>, digest: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>) = "Init";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
