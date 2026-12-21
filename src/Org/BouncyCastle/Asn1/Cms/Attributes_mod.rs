use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+Attributes")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "Attributes", feature = "Org+BouncyCastle+Asn1+Cms+Attributes")]
    class Attributes: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            virtual(6) fn GetAttributes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attribute>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>;
            ctor fn New_Asn1EncodableVector1(v: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            ctor fn New_Asn1Set0(attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1EncodableVector1(v: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
            inst fn _ctor_Asn1Set0(attributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
        }
    }
}
