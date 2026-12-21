use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateCollection"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509CertificateCollection", feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection")]
    class X509CertificateCollection: crate::System::Collections::CollectionBase {
        types {
            #[cfg(feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator")]
            pub X509CertificateEnumerator = crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator;
        }
        methods {
            inst fn AddRange(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection_X509CertificateEnumerator>;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_X509CertificateCollection1(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_X509CertificateCollection1(value: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>) = ".ctor";
            inst fn get_Item(index: i32) -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509CertificateCollection/X509CertificateEnumerator", feature = "System+Security+Cryptography+X509Certificates+X509CertificateCollection+X509CertificateEnumerator")]
    class X509CertificateCollection_X509CertificateEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub enumerator: __il::Gc<crate::System::Collections::IEnumerator>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(mappings: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>);
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(mappings: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509CertificateCollection>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate>;
        }
    }
}
