use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+DefaultTlsEncryptionCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "DefaultTlsEncryptionCredentials", feature = "Org+BouncyCastle+Crypto+Tls+DefaultTlsEncryptionCredentials")]
    class DefaultTlsEncryptionCredentials: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsEncryptionCredentials {
        fields {
            pub mContext: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>,
            pub mCertificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>,
            pub mPrivateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
        }
        methods {
            virtual(7) fn DecryptPreMasterSecret(encryptedPreMasterSecret: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, certificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            inst fn _ctor(context: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::TlsContext>, certificate: __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            virtual(5) fn get_Certificate() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::Certificate>;
        }
    }
}
