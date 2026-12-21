use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+CrlReason")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "CrlReason", feature = "Org+BouncyCastle+Asn1+X509+CrlReason")]
    class CrlReason: crate::Org::BouncyCastle::Asn1::DerEnumerated {
        consts {
            AACompromise: i32 = 10i32;
            AffiliationChanged: i32 = 3i32;
            CACompromise: i32 = 2i32;
            CertificateHold: i32 = 6i32;
            CessationOfOperation: i32 = 5i32;
            KeyCompromise: i32 = 1i32;
            PrivilegeWithdrawn: i32 = 9i32;
            RemoveFromCrl: i32 = 8i32;
            Superseded: i32 = 4i32;
            Unspecified: i32 = 0i32;
        }
        methods {
            ctor fn New_DerEnumerated1(reason: __il::Gc<crate::Org::BouncyCastle::Asn1::DerEnumerated>);
            ctor fn New_i32_0(reason: i32);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_DerEnumerated1(reason: __il::Gc<crate::Org::BouncyCastle::Asn1::DerEnumerated>) = ".ctor";
            inst fn _ctor_i32_0(reason: i32) = ".ctor";
        }
    }
}
