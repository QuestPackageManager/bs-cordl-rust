use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X509ExtensionCollection")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509ExtensionCollection", feature = "Mono+Security+X509+X509ExtensionCollection")]
    class X509ExtensionCollection: crate::System::Collections::CollectionBase {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub readOnly: bool,
        }
        methods {
            inst fn IndexOf(oid: __il::Gc<__il::Il2CppString>) -> i32;
            ctor fn New_0();
            ctor fn New_ASN1_1(asn1: __il::Gc<crate::Mono::Security::ASN1>);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ASN1_1(asn1: __il::Gc<crate::Mono::Security::ASN1>) = ".ctor";
            inst fn get_Item(oid: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Mono::Security::X509::X509Extension>;
        }
    }
}
