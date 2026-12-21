use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+TbsCertificateStructure")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "TbsCertificateStructure", feature = "Org+BouncyCastle+Asn1+X509+TbsCertificateStructure")]
    class TbsCertificateStructure: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub signature: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub startDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub endDate: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>,
            pub subject: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub subjectPublicKeyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>,
            pub issuerUniqueID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub subjectUniqueID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure> = "GetInstance";
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_EndDate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
            inst fn get_Extensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_IssuerUniqueID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_Signature() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_StartDate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
            inst fn get_Subject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_SubjectPublicKeyInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>;
            inst fn get_SubjectUniqueID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_Version() -> i32;
            inst fn get_VersionNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
