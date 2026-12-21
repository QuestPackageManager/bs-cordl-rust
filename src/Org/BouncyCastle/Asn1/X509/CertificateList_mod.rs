use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+CertificateList")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "CertificateList", feature = "Org+BouncyCastle+Asn1+X509+CertificateList")]
    class CertificateList: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub tbsCertList: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateList>,
            pub sigAlgID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub sig: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList> = "GetInstance";
            inst fn GetRevokedCertificateEnumeration() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetRevokedCertificates() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlEntry>>>;
            inst fn GetSignatureOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_NextUpdate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
            inst fn get_Signature() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_SignatureAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_TbsCertList() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::TbsCertificateList>;
            inst fn get_ThisUpdate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Time>;
            inst fn get_Version() -> i32;
        }
    }
}
