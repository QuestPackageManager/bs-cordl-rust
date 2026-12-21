use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+RsaKeyGenerationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "RsaKeyGenerationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+RsaKeyGenerationParameters")]
    class RsaKeyGenerationParameters: crate::Org::BouncyCastle::Crypto::KeyGenerationParameters {
        fields {
            pub publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub certainty: i32,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, strength: i32, certainty: i32);
            inst fn _ctor(publicExponent: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, strength: i32, certainty: i32) = ".ctor";
            inst fn get_Certainty() -> i32;
            inst fn get_PublicExponent() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
