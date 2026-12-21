use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+KeyAgreeRecipientIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "KeyAgreeRecipientIdentifier", feature = "Org+BouncyCastle+Asn1+Cms+KeyAgreeRecipientIdentifier")]
    class KeyAgreeRecipientIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>,
            pub rKeyID: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientKeyIdentifier>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientIdentifier> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::KeyAgreeRecipientIdentifier> = "GetInstance";
            ctor fn New_IssuerAndSerialNumber0(issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>);
            ctor fn New_RecipientKeyIdentifier1(rKeyID: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientKeyIdentifier>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_IssuerAndSerialNumber0(issuerSerial: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>) = ".ctor";
            inst fn _ctor_RecipientKeyIdentifier1(rKeyID: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientKeyIdentifier>) = ".ctor";
            inst fn get_IssuerAndSerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>;
            inst fn get_RKeyID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientKeyIdentifier>;
        }
    }
}
