use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+KekRecipientInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "KekRecipientInfo", feature = "Org+BouncyCastle+Asn1+Cms+KekRecipientInfo")]
    class KekRecipientInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub kekID: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekIdentifier>,
            pub keyEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekRecipientInfo> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekRecipientInfo> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_KekIdentifier_AlgorithmIdentifier_Asn1OctetString0(kekID: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekIdentifier>, keyEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_KekIdentifier_AlgorithmIdentifier_Asn1OctetString0(kekID: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekIdentifier>, keyEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn get_EncryptedKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_KekID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KekIdentifier>;
            inst fn get_KeyEncryptionAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
