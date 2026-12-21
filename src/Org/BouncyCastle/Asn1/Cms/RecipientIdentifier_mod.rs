use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+RecipientIdentifier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "RecipientIdentifier", feature = "Org+BouncyCastle+Asn1+Cms+RecipientIdentifier")]
    class RecipientIdentifier: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::RecipientIdentifier>;
            ctor fn New_Asn1Object2(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            ctor fn New_Asn1OctetString1(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_IssuerAndSerialNumber0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Object2(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) = ".ctor";
            inst fn _ctor_Asn1OctetString1(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_IssuerAndSerialNumber0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>) = ".ctor";
            inst fn get_ID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            inst fn get_IsTagged() -> bool;
        }
    }
}
