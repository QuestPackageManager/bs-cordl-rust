use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+KeyAgreeRecipientInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "KeyAgreeRecipientInfo", feature = "Org+BouncyCastle+Asn1+Cms+KeyAgreeRecipientInfo")]
    class KeyAgreeRecipientInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub originator: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorIdentifierOrKey>,
            pub ukm: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub keyEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub recipientEncryptedKeys: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientInfo> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientInfo> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_OriginatorIdentifierOrKey_Asn1OctetString_AlgorithmIdentifier_Asn1Sequence0(originator: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorIdentifierOrKey>, ukm: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, keyEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, recipientEncryptedKeys: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_OriginatorIdentifierOrKey_Asn1OctetString_AlgorithmIdentifier_Asn1Sequence0(originator: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorIdentifierOrKey>, ukm: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, keyEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, recipientEncryptedKeys: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_KeyEncryptionAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_Originator() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorIdentifierOrKey>;
            inst fn get_RecipientEncryptedKeys() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
            inst fn get_UserKeyingMaterial() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
