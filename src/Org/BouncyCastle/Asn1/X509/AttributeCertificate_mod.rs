use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+AttributeCertificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "AttributeCertificate", feature = "Org+BouncyCastle+Asn1+X509+AttributeCertificate")]
    class AttributeCertificate: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub acinfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificateInfo>,
            pub signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub signatureValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificate>;
            inst fn GetSignatureOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_AttributeCertificateInfo_AlgorithmIdentifier_DerBitString0(acinfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificateInfo>, signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signatureValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_AttributeCertificateInfo_AlgorithmIdentifier_DerBitString0(acinfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificateInfo>, signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signatureValue: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn get_ACInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeCertificateInfo>;
            inst fn get_SignatureAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_SignatureValue() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
        }
    }
}
