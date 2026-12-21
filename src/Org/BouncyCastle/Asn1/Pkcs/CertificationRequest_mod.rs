use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Pkcs+CertificationRequest")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Pkcs", "CertificationRequest", feature = "Org+BouncyCastle+Asn1+Pkcs+CertificationRequest")]
    class CertificationRequest: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub reqInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::CertificationRequestInfo>,
            pub sigAlgId: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub sigBits: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
        }
        methods {
            inst fn GetCertificationRequestInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::CertificationRequestInfo>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::CertificationRequest>;
            inst fn GetSignatureOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_0();
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_CertificationRequestInfo_AlgorithmIdentifier_DerBitString1(requestInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::CertificationRequestInfo>, algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signature: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_CertificationRequestInfo_AlgorithmIdentifier_DerBitString1(requestInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Pkcs::CertificationRequestInfo>, algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signature: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>) = ".ctor";
            inst fn get_Signature() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_SignatureAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
        }
    }
}
