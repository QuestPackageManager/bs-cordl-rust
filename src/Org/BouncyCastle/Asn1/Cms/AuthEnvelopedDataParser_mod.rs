use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+AuthEnvelopedDataParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "AuthEnvelopedDataParser", feature = "Org+BouncyCastle+Asn1+Cms+AuthEnvelopedDataParser")]
    class AuthEnvelopedDataParser: __il::Il2CppObject {
        fields {
            pub seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>,
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub nextObject: __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>,
            pub originatorInfoCalled: bool,
        }
        methods {
            inst fn GetAuthAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            inst fn GetAuthEncryptedContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfoParser>;
            inst fn GetMac() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn GetOriginatorInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>;
            inst fn GetRecipientInfos() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            inst fn GetUnauthAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>);
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>) = ".ctor";
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
