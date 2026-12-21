use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Security+X509+X509CertificateCollection")]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509CertificateCollection", feature = "Mono+Security+X509+X509CertificateCollection")]
    class X509CertificateCollection: crate::System::Collections::CollectionBase {
        implements {
            crate::System::Collections::IEnumerable,
        }
        types {
            #[cfg(feature = "Mono+Security+X509+X509CertificateCollection+X509CertificateEnumerator")]
            pub X509CertificateEnumerator = crate::Mono::Security::X509::X509CertificateCollection_X509CertificateEnumerator;
        }
        methods {
            inst fn Add(value: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> i32;
            inst fn AddRange(value: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>);
            inst fn Compare(array1: __il::Gc<__il::Il2CppArray<u8>>, array2: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn Contains(value: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> bool;
            inst fn GetEnumerator() -> __il::Gc<crate::Mono::Security::X509::X509CertificateCollection_X509CertificateEnumerator>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IndexOf(value: __il::Gc<crate::Mono::Security::X509::X509Certificate>) -> i32;
            ctor fn New();
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<crate::Mono::Security::X509::X509Certificate>;
        }
    }
}
#[cfg(
    feature = "cordl_class_Mono+Security+X509+X509CertificateCollection+X509CertificateEnumerator"
)]
cordl_type! {
    #[il2cpp("Mono.Security.X509", "X509CertificateCollection/X509CertificateEnumerator", feature = "Mono+Security+X509+X509CertificateCollection+X509CertificateEnumerator")]
    class X509CertificateCollection_X509CertificateEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub enumerator: __il::Gc<crate::System::Collections::IEnumerator>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(mappings: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>);
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(mappings: __il::Gc<crate::Mono::Security::X509::X509CertificateCollection>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::Mono::Security::X509::X509Certificate>;
        }
    }
}
