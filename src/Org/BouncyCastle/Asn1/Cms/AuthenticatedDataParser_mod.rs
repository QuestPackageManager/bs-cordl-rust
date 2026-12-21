use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+AuthenticatedDataParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "AuthenticatedDataParser", feature = "Org+BouncyCastle+Asn1+Cms+AuthenticatedDataParser")]
    class AuthenticatedDataParser: __il::Il2CppObject {
        fields {
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>,
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub nextObject: __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>,
            pub originatorInfoCalled: bool,
        }
        methods {
            inst fn GetAuthAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            inst fn GetDigestAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn GetEnapsulatedContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfoParser>;
            inst fn GetMac() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn GetMacAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn GetOriginatorInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>;
            inst fn GetRecipientInfos() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            inst fn GetUnauthAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>);
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>) = ".ctor";
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
