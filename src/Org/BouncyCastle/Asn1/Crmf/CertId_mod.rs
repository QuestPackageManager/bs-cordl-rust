use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+CertId")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "CertId", feature = "Org+BouncyCastle+Asn1+Crmf+CertId")]
    class CertId: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertId> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertId> = "GetInstance";
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(6) fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            virtual(7) fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
