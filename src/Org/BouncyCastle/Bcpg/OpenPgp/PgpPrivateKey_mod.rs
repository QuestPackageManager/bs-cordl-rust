use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpPrivateKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpPrivateKey", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpPrivateKey")]
    class PgpPrivateKey: __il::Il2CppObject {
        fields {
            pub keyID: i64,
            pub publicKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>,
            pub privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
        }
        methods {
            ctor fn New(keyID: i64, publicKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            inst fn _ctor(keyID: i64, publicKeyPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn get_Key() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            inst fn get_KeyId() -> i64;
            inst fn get_PublicKeyPacket() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>;
        }
    }
}
