use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+Ecc+MQVuserKeyingMaterial")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms.Ecc", "MQVuserKeyingMaterial", feature = "Org+BouncyCastle+Asn1+Cms+Ecc+MQVuserKeyingMaterial")]
    class MQVuserKeyingMaterial: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey>,
            pub addedukm: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Ecc::MQVuserKeyingMaterial> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Ecc::MQVuserKeyingMaterial> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_OriginatorPublicKey_Asn1OctetString0(ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey>, addedukm: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_OriginatorPublicKey_Asn1OctetString0(ephemeralPublicKey: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey>, addedukm: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn get_AddedUkm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_EphemeralPublicKey() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorPublicKey>;
        }
    }
}
