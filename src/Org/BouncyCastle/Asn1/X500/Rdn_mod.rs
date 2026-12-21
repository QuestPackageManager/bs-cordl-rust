use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X500+Rdn")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X500", "Rdn", feature = "Org+BouncyCastle+Asn1+X500+Rdn")]
    class Rdn: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub values: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            virtual(8) fn GetFirst() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::AttributeTypeAndValue>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::Rdn>;
            virtual(9) fn GetTypesAndValues() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X500::AttributeTypeAndValue>>>;
            ctor fn New_Asn1Set0(values: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            ctor fn New_AttributeTypeAndValue2(attrTAndV: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::AttributeTypeAndValue>);
            ctor fn New_DerObjectIdentifier_Asn1Encodable1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_Il2CppArray3(aAndVs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X500::AttributeTypeAndValue>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Set0(values: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn _ctor_AttributeTypeAndValue2(attrTAndV: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::AttributeTypeAndValue>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Asn1Encodable1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, value: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_Il2CppArray3(aAndVs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X500::AttributeTypeAndValue>>>) = ".ctor";
            virtual(7) fn get_Count() -> i32;
            virtual(6) fn get_IsMultiValued() -> bool;
        }
    }
}
