use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+OidEnumerator")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "OidEnumerator", feature = "System+Security+Cryptography+OidEnumerator")]
    class OidEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub _oids: __il::Gc<crate::System::Security::Cryptography::OidCollection>,
            pub _current: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(oids: __il::Gc<crate::System::Security::Cryptography::OidCollection>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(oids: __il::Gc<crate::System::Security::Cryptography::OidCollection>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Security::Cryptography::Oid>;
        }
    }
}
