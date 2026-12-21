use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+KeyTransRecipientInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "KeyTransRecipientInfo", feature = "Org+BouncyCastle+Asn1+Cms+KeyTransRecipientInfo")]
    class KeyTransRecipientInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub rid: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientIdentifier>,
            pub keyEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyTransRecipientInfo>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_RecipientIdentifier_AlgorithmIdentifier_Asn1OctetString0(rid: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientIdentifier>, keyEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_RecipientIdentifier_AlgorithmIdentifier_Asn1OctetString0(rid: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientIdentifier>, keyEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn get_EncryptedKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_KeyEncryptionAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_RecipientIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientIdentifier>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
