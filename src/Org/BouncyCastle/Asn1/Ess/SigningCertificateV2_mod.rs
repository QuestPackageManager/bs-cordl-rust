use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ess+SigningCertificateV2")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ess", "SigningCertificateV2", feature = "Org+BouncyCastle+Asn1+Ess+SigningCertificateV2")]
    class SigningCertificateV2: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub policies: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn GetCerts() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>>>;
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::SigningCertificateV2>;
            inst fn GetPolicies() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_EssCertIDv2_1(cert: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>);
            ctor fn New_Il2CppArray2(certs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>>>);
            ctor fn New_Il2CppArray_Il2CppArray3(certs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>>>, policies: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_EssCertIDv2_1(cert: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>) = ".ctor";
            inst fn _ctor_Il2CppArray2(certs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>>>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray3(certs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>>>, policies: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::PolicyInformation>>>) = ".ctor";
        }
    }
}
