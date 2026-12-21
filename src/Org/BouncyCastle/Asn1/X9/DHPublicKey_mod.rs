use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X9+DHPublicKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X9", "DHPublicKey", feature = "Org+BouncyCastle+Asn1+X9+DHPublicKey")]
    class DHPublicKey: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub y: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::DHPublicKey> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X9::DHPublicKey> = "GetInstance";
            ctor fn New(y: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(y: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>) = ".ctor";
            inst fn get_Y() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
