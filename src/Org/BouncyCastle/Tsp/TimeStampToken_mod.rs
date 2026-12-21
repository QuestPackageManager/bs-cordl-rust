use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TimeStampToken")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TimeStampToken", feature = "Org+BouncyCastle+Tsp+TimeStampToken")]
    class TimeStampToken: __il::Il2CppObject {
        fields {
            pub tsToken: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData>,
            pub tsaSignerInfo: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>,
            pub tstInfo: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampTokenInfo>,
            pub certID: __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampToken_CertID>,
        }
        types {
            #[cfg(feature = "Org+BouncyCastle+Tsp+TimeStampToken+CertID")]
            pub CertID = crate::Org::BouncyCastle::Tsp::TimeStampToken_CertID;
        }
        methods {
            inst fn GetAttributeCertificates(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetCertificates(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetCrls(_cordl_type: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            inst fn GetEncoded_0() -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            inst fn GetEncoded_Il2CppString1(encoding: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>> = "GetEncoded";
            ctor fn New_CmsSignedData1(signedData: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData>);
            ctor fn New_ContentInfo0(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            inst fn ToCmsSignedData() -> __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData>;
            inst fn Validate(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>);
            inst fn _ctor_CmsSignedData1(signedData: __il::Gc<crate::Org::BouncyCastle::Cms::CmsSignedData>) = ".ctor";
            inst fn _ctor_ContentInfo0(contentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn get_SignedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            inst fn get_SignerID() -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerID>;
            inst fn get_TimeStampInfo() -> __il::Gc<crate::Org::BouncyCastle::Tsp::TimeStampTokenInfo>;
            inst fn get_UnsignedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Tsp+TimeStampToken+CertID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Tsp", "TimeStampToken/CertID", feature = "Org+BouncyCastle+Tsp+TimeStampToken+CertID")]
    class TimeStampToken_CertID: __il::Il2CppObject {
        fields {
            pub certID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertID>,
            pub certIDv2: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>,
        }
        methods {
            inst fn GetCertHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetHashAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn GetHashAlgorithmName() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_EssCertID0(certID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertID>);
            ctor fn New_EssCertIDv2_1(certID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>);
            inst fn _ctor_EssCertID0(certID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertID>) = ".ctor";
            inst fn _ctor_EssCertIDv2_1(certID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ess::EssCertIDv2>) = ".ctor";
            inst fn get_IssuerSerial() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>;
        }
    }
}
