use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+EncryptedContentInfoParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "EncryptedContentInfoParser", feature = "Org+BouncyCastle+Asn1+Cms+EncryptedContentInfoParser")]
    class EncryptedContentInfoParser: __il::Il2CppObject {
        fields {
            pub _contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub _contentEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub _encryptedContent: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObjectParser>,
        }
        methods {
            inst fn GetEncryptedContent(tag: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IAsn1Convertible>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>);
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>) = ".ctor";
            inst fn get_ContentEncryptionAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_ContentType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
