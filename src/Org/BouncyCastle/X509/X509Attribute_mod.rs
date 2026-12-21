use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+X509Attribute")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "X509Attribute", feature = "Org+BouncyCastle+X509+X509Attribute")]
    class X509Attribute: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub attr: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeX509>,
        }
        methods {
            inst fn GetValues() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>>>;
            ctor fn New_Asn1Encodable0(at: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_Il2CppString_Asn1Encodable1(oid: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_Il2CppString_Asn1EncodableVector2(oid: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Encodable0(at: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_Il2CppString_Asn1Encodable1(oid: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_Il2CppString_Asn1EncodableVector2(oid: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
            inst fn get_Oid() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
