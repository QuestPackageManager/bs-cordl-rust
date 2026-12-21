use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CertificateType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CertificateType", feature = "Org+BouncyCastle+Crypto+Tls+CertificateType")]
    class CertificateType: __il::Il2CppObject {
        consts {
            OpenPGP: u8 = 1u8;
            RawPublicKey: u8 = 2u8;
            X509: u8 = 0u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
