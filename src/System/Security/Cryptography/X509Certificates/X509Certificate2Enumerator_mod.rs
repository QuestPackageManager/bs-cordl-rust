use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509Certificate2Enumerator"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509Certificate2Enumerator", feature = "System+Security+Cryptography+X509Certificates+X509Certificate2Enumerator")]
    class X509Certificate2Enumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub enumerator: __il::Gc<crate::System::Collections::IEnumerator>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(collection: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>);
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(collection: __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2Collection>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509Certificate2>;
        }
    }
}
