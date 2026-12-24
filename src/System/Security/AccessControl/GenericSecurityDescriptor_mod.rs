use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+GenericSecurityDescriptor")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "GenericSecurityDescriptor", feature = "System+Security+AccessControl+GenericSecurityDescriptor")]
    class GenericSecurityDescriptor: __il::Il2CppObject, contract = GenericSecurityDescriptor_Methods {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(4) fn set_Group(value: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>);
            abstract(5) fn set_Owner(value: __il::Gc<crate::System::Security::Principal::SecurityIdentifier>);
        }
    }
}
