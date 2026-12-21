use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+GenericSecurityDescriptor")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "GenericSecurityDescriptor", feature = "System+Security+AccessControl+GenericSecurityDescriptor")]
    class GenericSecurityDescriptor: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn set_Group(value: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>);
            virtual(5) fn set_Owner(value: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>);
        }
    }
}
