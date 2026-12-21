use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+X509CertificateStructure")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "X509CertificateStructure", feature = "Org+BouncyCastle+Asn1+X509+X509CertificateStructure")]
    class X509CertificateStructure: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub tbsCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure>,
            pub sigAlgID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub sig: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509CertificateStructure> = "GetInstance";
            inst fn GetSignatureOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_TbsCertificateStructure_AlgorithmIdentifier_DerBitString0(tbsCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure>, sigAlgID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, sig: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_TbsCertificateStructure_AlgorithmIdentifier_DerBitString0(tbsCert: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure>, sigAlgID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, sig: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn get_EndDate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            inst fn get_Signature() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_SignatureAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_StartDate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
            inst fn get_Subject() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_SubjectPublicKeyInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>;
            inst fn get_TbsCertificate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateStructure>;
            inst fn get_Version() -> i32;
        }
    }
}
