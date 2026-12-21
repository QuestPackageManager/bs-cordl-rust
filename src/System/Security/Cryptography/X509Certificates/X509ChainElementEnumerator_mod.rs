use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Security+Cryptography+X509Certificates+X509ChainElementEnumerator"
)]
cordl_type! {
    #[il2cpp("System.Security.Cryptography.X509Certificates", "X509ChainElementEnumerator", feature = "System+Security+Cryptography+X509Certificates+X509ChainElementEnumerator")]
    class X509ChainElementEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub enumerator: __il::Gc<crate::System::Collections::IEnumerator>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(enumerable: __il::Gc<crate::System::Collections::IEnumerable>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(enumerable: __il::Gc<crate::System::Collections::IEnumerable>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Security::Cryptography::X509Certificates::X509ChainElement>;
        }
    }
}
