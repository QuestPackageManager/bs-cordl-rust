use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+AbstractTlsSignerCredentials")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "AbstractTlsSignerCredentials", feature = "Org+BouncyCastle+Crypto+Tls+AbstractTlsSignerCredentials")]
    class AbstractTlsSignerCredentials: crate::Org::BouncyCastle::Crypto::Tls::AbstractTlsCredentials, contract = AbstractTlsSignerCredentials_Methods {
        implements {
            crate::Org::BouncyCastle::Crypto::Tls::TlsCredentials,
            crate::Org::BouncyCastle::Crypto::Tls::TlsSignerCredentials,
        }
        methods {
            abstract(8) fn GenerateCertificateSignature(hash: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(9) fn get_SignatureAndHashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Crypto::Tls::SignatureAndHashAlgorithm>;
        }
    }
}
