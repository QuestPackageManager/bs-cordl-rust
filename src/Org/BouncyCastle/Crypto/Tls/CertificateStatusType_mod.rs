use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Tls+CertificateStatusType")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Tls", "CertificateStatusType", feature = "Org+BouncyCastle+Crypto+Tls+CertificateStatusType")]
    class CertificateStatusType: __il::Il2CppObject, contract = CertificateStatusType_Methods {
        consts {
            ocsp: u8 = 1u8;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
