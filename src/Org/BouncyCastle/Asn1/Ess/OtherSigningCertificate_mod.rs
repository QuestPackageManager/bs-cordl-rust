use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ess+OtherSigningCertificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ess", "OtherSigningCertificate", feature = "Org+BouncyCastle+Asn1+Ess+OtherSigningCertificate")]
    class OtherSigningCertificate: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub policies: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn GetCerts() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Ess::OtherCertID>>>;
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::OtherSigningCertificate>;
            inst fn GetPolicies() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_OtherCertID1(otherCertID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::OtherCertID>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_OtherCertID1(otherCertID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::OtherCertID>) = ".ctor";
        }
    }
}
