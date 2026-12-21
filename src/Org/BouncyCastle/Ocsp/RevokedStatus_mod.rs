use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Ocsp+RevokedStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Ocsp", "RevokedStatus", feature = "Org+BouncyCastle+Ocsp+RevokedStatus")]
    class RevokedStatus: crate::Org::BouncyCastle::Ocsp::CertificateStatus {
        fields {
            pub info: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::RevokedInfo>,
        }
        methods {
            ctor fn New_DateTime_i32_1(revocationDate: crate::System::DateTime, reason: i32);
            ctor fn New_RevokedInfo0(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::RevokedInfo>);
            inst fn _ctor_DateTime_i32_1(revocationDate: crate::System::DateTime, reason: i32) = ".ctor";
            inst fn _ctor_RevokedInfo0(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::RevokedInfo>) = ".ctor";
            inst fn get_HasRevocationReason() -> bool;
            inst fn get_RevocationReason() -> i32;
            inst fn get_RevocationTime() -> crate::System::DateTime;
        }
    }
}
