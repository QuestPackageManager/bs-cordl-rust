use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ess+SigningCertificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ess", "SigningCertificate", feature = "Org+BouncyCastle+Asn1+Ess+SigningCertificate")]
    class SigningCertificate: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub policies: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn GetCerts() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertID>>>;
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::SigningCertificate>;
            inst fn GetPolicies() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_EssCertID1(essCertID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertID>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_EssCertID1(essCertID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertID>) = ".ctor";
        }
    }
}
