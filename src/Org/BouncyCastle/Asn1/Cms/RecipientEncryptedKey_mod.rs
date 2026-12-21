use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+RecipientEncryptedKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "RecipientEncryptedKey", feature = "Org+BouncyCastle+Asn1+Cms+RecipientEncryptedKey")]
    class RecipientEncryptedKey: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub identifier: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientIdentifier>,
            pub encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientEncryptedKey> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientEncryptedKey> = "GetInstance";
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_KeyAgreeRecipientIdentifier_Asn1OctetString1(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientIdentifier>, encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_KeyAgreeRecipientIdentifier_Asn1OctetString1(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientIdentifier>, encryptedKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn get_EncryptedKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_Identifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientIdentifier>;
        }
    }
}
