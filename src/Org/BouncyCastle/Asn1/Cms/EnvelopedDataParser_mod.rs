use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+EnvelopedDataParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "EnvelopedDataParser", feature = "Org+BouncyCastle+Asn1+Cms+EnvelopedDataParser")]
    class EnvelopedDataParser: __il::Il2CppObject {
        fields {
            pub _seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>,
            pub _version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub _nextObject: __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>,
            pub _originatorInfoCalled: bool,
        }
        methods {
            inst fn GetEncryptedContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::EncryptedContentInfoParser>;
            inst fn GetOriginatorInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>;
            inst fn GetRecipientInfos() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            inst fn GetUnprotectedAttrs() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>);
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>) = ".ctor";
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
