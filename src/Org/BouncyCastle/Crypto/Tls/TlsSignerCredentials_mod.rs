use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+TlsSignerCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "TlsSignerCredentials", feature = "Org+BouncyCastle+Crypto+Tls+TlsSignerCredentials")]
    interface TlsSignerCredentials, contract = TlsSignerCredentials_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials,
        }
        methods {
            virtual(0) fn GenerateCertificateSignature(hash: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(1) fn get_SignatureAndHashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>;
        }
    }
}
