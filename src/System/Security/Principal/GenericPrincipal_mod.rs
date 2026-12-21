use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Principal+GenericPrincipal")]
cordl_type! {
    #[il2cpp("System.Security.Principal", "GenericPrincipal", feature = "System+Security+Principal+GenericPrincipal")]
    class GenericPrincipal: crate::System::Security::Claims::ClaimsPrincipal {
        fields {
            pub m_identity: __il::Gc<crate::System::Security::Principal::IIdentity>,
            pub m_roles: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(identity: __il::Gc<crate::System::Security::Principal::IIdentity>, roles: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(identity: __il::Gc<crate::System::Security::Principal::IIdentity>, roles: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
