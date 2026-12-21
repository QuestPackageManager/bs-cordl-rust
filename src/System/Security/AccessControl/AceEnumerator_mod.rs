use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+AceEnumerator")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "AceEnumerator", feature = "System+Security+AccessControl+AceEnumerator")]
    class AceEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub owner: __il::Gc<crate::System::Security::AccessControl::GenericAcl>,
            pub current: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(owner: __il::Gc<crate::System::Security::AccessControl::GenericAcl>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(owner: __il::Gc<crate::System::Security::AccessControl::GenericAcl>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Security::AccessControl::GenericAce>;
        }
    }
}
