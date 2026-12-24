use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+CommonObjectSecurity")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "CommonObjectSecurity", feature = "System+Security+AccessControl+CommonObjectSecurity")]
    class CommonObjectSecurity: crate::System::Security::AccessControl::ObjectSecurity, contract = CommonObjectSecurity_Methods {
        methods {
            inst fn GetAccessRules(includeExplicit: bool, includeInherited: bool, targetType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Security::AccessControl::AuthorizationRuleCollection>;
            ctor fn New(isContainer: bool);
            inst fn _ctor(isContainer: bool) = ".ctor";
        }
    }
}
