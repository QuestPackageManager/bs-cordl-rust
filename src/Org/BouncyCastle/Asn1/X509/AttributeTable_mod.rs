use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+AttributeTable")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "AttributeTable", feature = "Org+BouncyCastle+Asn1+X509+AttributeTable")]
    class AttributeTable: __il::Il2CppObject {
        fields {
            pub attributes: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn Get(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttributeX509>;
            ctor fn New_Asn1EncodableVector2(v: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            ctor fn New_Asn1Set3(s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            ctor fn New_Hashtable1(attrs: __il::Gc<crate::System::Collections::Hashtable>);
            ctor fn New_IDictionary0(attrs: __il::Gc<crate::System::Collections::IDictionary>);
            inst fn ToDictionary() -> __il::Gc<crate::System::Collections::IDictionary>;
            inst fn ToHashtable() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn _ctor_Asn1EncodableVector2(v: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
            inst fn _ctor_Asn1Set3(s: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn _ctor_Hashtable1(attrs: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn _ctor_IDictionary0(attrs: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
        }
    }
}
