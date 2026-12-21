use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+BasicOcspResponse")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "BasicOcspResponse", feature = "Org+BouncyCastle+Asn1+Ocsp+BasicOcspResponse")]
    class BasicOcspResponse: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub tbsResponseData: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData>,
            pub signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub signature: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>,
            pub certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn GetCerts() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::BasicOcspResponse> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::BasicOcspResponse> = "GetInstance";
            inst fn GetSignature() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn GetSignatureAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn GetSignatureOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetTbsResponseData() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_ResponseData_AlgorithmIdentifier_DerBitString_Asn1Sequence0(tbsResponseData: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData>, signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signature: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_ResponseData_AlgorithmIdentifier_DerBitString_Asn1Sequence0(tbsResponseData: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData>, signatureAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, signature: __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>, certs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_Certs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            inst fn get_Signature() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            inst fn get_SignatureAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_TbsResponseData() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponseData>;
        }
    }
}
