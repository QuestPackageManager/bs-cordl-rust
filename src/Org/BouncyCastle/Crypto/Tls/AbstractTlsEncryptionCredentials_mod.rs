use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsEncryptionCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsEncryptionCredentials", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsEncryptionCredentials")]
    class AbstractTlsEncryptionCredentials: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsCredentials, contract = AbstractTlsEncryptionCredentials_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials,
            crate::Org::BouncyCastle::Crypto::Tls::TlsEncryptionCredentials,
        }
        methods {
            abstract(7) fn DecryptPreMasterSecret(encryptedPreMasterSecret: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
