use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Pkcs+Pkcs12Entry")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Pkcs", "Pkcs12Entry", feature = "Org+BouncyCastle+Pkcs+Pkcs12Entry")]
    class Pkcs12Entry: __il::Il2CppObject, contract = Pkcs12Entry_Methods {
        fields {
            pub attributes: __il::Gc<crate::System::Collections::IDictionary>,
        }
        methods {
            inst fn GetBagAttributeKeys() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetBagAttribute_DerObjectIdentifier0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GetBagAttribute";
            inst fn GetBagAttribute_Il2CppString1(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "GetBagAttribute";
            ctor fn New(attributes: __il::Gc<crate::System::Collections::IDictionary>);
            inst fn _ctor(attributes: __il::Gc<crate::System::Collections::IDictionary>) = ".ctor";
            inst fn get_BagAttributeKeys() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn get_Item_DerObjectIdentifier0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "get_Item";
            inst fn get_Item_Il2CppString1(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable> = "get_Item";
        }
    }
}
