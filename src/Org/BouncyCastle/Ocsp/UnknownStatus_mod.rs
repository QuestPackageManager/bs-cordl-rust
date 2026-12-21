use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+UnknownStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "UnknownStatus", feature = "Org+BouncyCastle+Ocsp+UnknownStatus")]
    class UnknownStatus: crate::Org::BouncyCastle::Ocsp::CertificateStatus {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
