use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Utilities+CipherKeyGeneratorFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Utilities", "CipherKeyGeneratorFactory", feature = "Org+BouncyCastle+Crypto+Utilities+CipherKeyGeneratorFactory")]
    class CipherKeyGeneratorFactory: __il::Il2CppObject {
        methods {
            static fn CreateCipherKeyGenerator(random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, keySize: i32) -> __il::Gc<crate::Org::BouncyCastle::Crypto::CipherKeyGenerator>;
            static fn CreateKeyGenerator(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::CipherKeyGenerator>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
