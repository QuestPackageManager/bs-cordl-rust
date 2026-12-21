use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+OriginatorIdentifierOrKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "OriginatorIdentifierOrKey", feature = "Org+BouncyCastle+Asn1+Cms+OriginatorIdentifierOrKey")]
    class OriginatorIdentifierOrKey: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(o: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorIdentifierOrKey> = "GetInstance";
            static fn GetInstance_Il2CppObject1(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorIdentifierOrKey> = "GetInstance";
            ctor fn New_Asn1Object4(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            ctor fn New_Asn1OctetString1(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_Asn1TaggedObject5(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>);
            ctor fn New_IssuerAndSerialNumber0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>);
            ctor fn New_OriginatorPublicKey3(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey>);
            ctor fn New_SubjectKeyIdentifier2(id: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectKeyIdentifier>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Object4(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) = ".ctor";
            inst fn _ctor_Asn1OctetString1(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_Asn1TaggedObject5(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>) = ".ctor";
            inst fn _ctor_IssuerAndSerialNumber0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>) = ".ctor";
            inst fn _ctor_OriginatorPublicKey3(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey>) = ".ctor";
            inst fn _ctor_SubjectKeyIdentifier2(id: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectKeyIdentifier>) = ".ctor";
            inst fn get_ID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
            inst fn get_IssuerAndSerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::IssuerAndSerialNumber>;
            inst fn get_OriginatorKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey>;
            inst fn get_OriginatorPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey>;
            inst fn get_SubjectKeyIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectKeyIdentifier>;
        }
    }
}
