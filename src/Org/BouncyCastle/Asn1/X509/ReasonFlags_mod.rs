use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+ReasonFlags")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "ReasonFlags", feature = "Org+BouncyCastle+Asn1+X509+ReasonFlags")]
    class ReasonFlags: crate::Org::BouncyCastle::Asn1::DerBitString {
        consts {
            AACompromise: i32 = 32768i32;
            AffiliationChanged: i32 = 16i32;
            CACompromise: i32 = 32i32;
            CertificateHold: i32 = 2i32;
            CessationOfOperation: i32 = 4i32;
            KeyCompromise: i32 = 64i32;
            PrivilegeWithdrawn: i32 = 1i32;
            Superseded: i32 = 8i32;
            Unused: i32 = 128i32;
        }
        methods {
            ctor fn New_DerBitString1(reasons: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            ctor fn New_i32_0(reasons: i32);
            inst fn _ctor_DerBitString1(reasons: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn _ctor_i32_0(reasons: i32) = ".ctor";
        }
    }
}
