use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+AttributeTable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "AttributeTable", feature = "Org+BouncyCastle+Asn1+Cms+AttributeTable")]
    class AttributeTable: __il::Il2CppObject {
        fields {
            pub attributes: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn Add(attrType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, attrValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            inst fn AddAttribute(a: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attribute>);
            inst fn Get(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attribute>;
            inst fn GetAll(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>;
            ctor fn New_Asn1EncodableVector2(v: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            ctor fn New_Asn1Set3(s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            ctor fn New_Attributes4(attrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>);
            ctor fn New_Hashtable0(attrs: __il::Gc<crate::System::Collections::Hashtable>);
            ctor fn New_IDictionary1(attrs: __il::Gc<crate::System::Collections::IDictionary>);
            inst fn Remove(attrType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            inst fn ToAsn1EncodableVector() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>;
            inst fn ToAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>;
            inst fn ToDictionary() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn ToHashtable() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn _ctor_Asn1EncodableVector2(v: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
            inst fn _ctor_Asn1Set3(s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn _ctor_Attributes4(attrs: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>) = ".ctor";
            inst fn _ctor_Hashtable0(attrs: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn _ctor_IDictionary1(attrs: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attribute>;
        }
    }
}
