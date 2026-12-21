use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+V2Form")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "V2Form", feature = "Org+BouncyCastle+Asn1+X509+V2Form")]
    class V2Form: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>,
            pub baseCertificateID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>,
            pub objectDigestInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::V2Form> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::V2Form> = "GetInstance";
            ctor fn New_Asn1Sequence4(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_GeneralNames0(issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>);
            ctor fn New_GeneralNames_IssuerSerial1(issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, baseCertificateID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>);
            ctor fn New_GeneralNames_IssuerSerial_ObjectDigestInfo3(issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, baseCertificateID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>, objectDigestInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo>);
            ctor fn New_GeneralNames_ObjectDigestInfo2(issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, objectDigestInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence4(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_GeneralNames0(issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>) = ".ctor";
            inst fn _ctor_GeneralNames_IssuerSerial1(issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, baseCertificateID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>) = ".ctor";
            inst fn _ctor_GeneralNames_IssuerSerial_ObjectDigestInfo3(issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, baseCertificateID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>, objectDigestInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo>) = ".ctor";
            inst fn _ctor_GeneralNames_ObjectDigestInfo2(issuerName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, objectDigestInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo>) = ".ctor";
            inst fn get_BaseCertificateID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>;
            inst fn get_IssuerName() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>;
            inst fn get_ObjectDigestInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::ObjectDigestInfo>;
        }
    }
}
