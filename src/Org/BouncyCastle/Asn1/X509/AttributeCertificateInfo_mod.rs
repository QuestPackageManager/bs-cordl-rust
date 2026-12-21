use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+AttributeCertificateInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "AttributeCertificateInfo", feature = "Org+BouncyCastle+Asn1+X509+AttributeCertificateInfo")]
    class AttributeCertificateInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub holder: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Holder>,
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertIssuer>,
            pub signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub attrCertValidityPeriod: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertValidityPeriod>,
            pub attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub issuerUniqueID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificateInfo> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificateInfo> = "GetInstance";
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_AttrCertValidityPeriod() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertValidityPeriod>;
            inst fn get_Attributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            inst fn get_Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_Holder() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Holder>;
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertIssuer>;
            inst fn get_IssuerUniqueID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_Signature() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
