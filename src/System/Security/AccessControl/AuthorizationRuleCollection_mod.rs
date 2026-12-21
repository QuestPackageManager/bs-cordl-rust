use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+AuthorizationRuleCollection")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "AuthorizationRuleCollection", feature = "System+Security+AccessControl+AuthorizationRuleCollection")]
    class AuthorizationRuleCollection: crate::System::Collections::ReadOnlyCollectionBase {
        methods {
            ctor fn New(rules: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Security::AccessControl::AuthorizationRule>>>);
            inst fn _ctor(rules: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Security::AccessControl::AuthorizationRule>>>) = ".ctor";
        }
    }
}
