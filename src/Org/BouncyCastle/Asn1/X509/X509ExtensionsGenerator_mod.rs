use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+X509ExtensionsGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "X509ExtensionsGenerator", feature = "Org+BouncyCastle+Asn1+X509+X509ExtensionsGenerator")]
    class X509ExtensionsGenerator: __il::Il2CppObject {
        fields {
            pub extensions: __il::Gc<crate::System::Collections::IDictionary>,
            pub extOrdering: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            inst fn AddExtension_Asn1Encodable0(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, extValue: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "AddExtension";
            inst fn AddExtension_Il2CppArray1(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, critical: bool, extValue: __il::Gc<__il::Il2CppArray<u8>>) = "AddExtension";
            inst fn Generate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_IsEmpty() -> bool;
        }
    }
}
