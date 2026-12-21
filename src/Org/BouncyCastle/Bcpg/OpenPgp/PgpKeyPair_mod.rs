use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpKeyPair")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpKeyPair", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpKeyPair")]
    class PgpKeyPair: __il::Il2CppObject {
        fields {
            pub _cordl_pub: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>,
            pub _cordl_priv: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>,
        }
        methods {
            ctor fn New_PgpPublicKey_PgpPrivateKey2(_cordl_pub: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, _cordl_priv: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>);
            ctor fn New_PublicKeyAlgorithmTag_AsymmetricCipherKeyPair_DateTime0(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, keyPair: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>, _cordl_time: crate::System::DateTime);
            ctor fn New_PublicKeyAlgorithmTag_AsymmetricKeyParameter_AsymmetricKeyParameter_DateTime1(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, _cordl_time: crate::System::DateTime);
            inst fn _ctor_PgpPublicKey_PgpPrivateKey2(_cordl_pub: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, _cordl_priv: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>) = ".ctor";
            inst fn _ctor_PublicKeyAlgorithmTag_AsymmetricCipherKeyPair_DateTime0(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, keyPair: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricCipherKeyPair>, _cordl_time: crate::System::DateTime) = ".ctor";
            inst fn _ctor_PublicKeyAlgorithmTag_AsymmetricKeyParameter_AsymmetricKeyParameter_DateTime1(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, _cordl_time: crate::System::DateTime) = ".ctor";
            inst fn get_KeyId() -> i64;
            inst fn get_PrivateKey() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>;
            inst fn get_PublicKey() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>;
        }
    }
}
