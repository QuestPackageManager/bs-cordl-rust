use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Crmf+AttributeTypeAndValue")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Crmf", "AttributeTypeAndValue", feature = "Org+BouncyCastle+Asn1+Crmf+AttributeTypeAndValue")]
    class AttributeTypeAndValue: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub _cordl_type: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::AttributeTypeAndValue>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable2(_cordl_type: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_Il2CppString_Asn1Encodable1(oid: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable2(_cordl_type: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_Il2CppString_Asn1Encodable1(oid: __il::Gc<__il::Il2CppString>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            virtual(6) fn get_Type() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            virtual(7) fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>;
        }
    }
}
