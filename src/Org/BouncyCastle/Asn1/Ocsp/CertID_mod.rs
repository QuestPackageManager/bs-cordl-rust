use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+CertID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "CertID", feature = "Org+BouncyCastle+Asn1+Ocsp+CertID")]
    class CertID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub issuerNameHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub issuerKeyHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID> = "GetInstance";
            ctor fn New_AlgorithmIdentifier_Asn1OctetString_Asn1OctetString_DerInteger0(hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, issuerNameHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, issuerKeyHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_Asn1OctetString_Asn1OctetString_DerInteger0(hashAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, issuerNameHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, issuerKeyHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, serialNumber: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) = ".ctor";
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_HashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_IssuerKeyHash() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_IssuerNameHash() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
