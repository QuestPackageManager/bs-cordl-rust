use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsDssSigner")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsDssSigner", feature = "Org+BouncyCastle+Crypto+Tls+TlsDssSigner")]
    class TlsDssSigner: crate::Org::BouncyCastle::Crypto::Tls::TlsDsaSigner {
        methods {
            virtual(27) fn CreateDsaImpl(hashAlgorithm: u8) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IDsa>;
            virtual(23) fn IsValidPublicKey(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> bool;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(26) fn get_SignatureAlgorithm() -> u8;
        }
    }
}
