use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsEncryptionCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsEncryptionCredentials", feature = "Org+BouncyCastle+Crypto+Tls+TlsEncryptionCredentials")]
    interface TlsEncryptionCredentials, contract = TlsEncryptionCredentials_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials,
        }
        methods {
            virtual(0) fn DecryptPreMasterSecret(encryptedPreMasterSecret: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
        }
    }
}
