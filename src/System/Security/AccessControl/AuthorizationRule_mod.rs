use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+AuthorizationRule")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "AuthorizationRule", feature = "System+Security+AccessControl+AuthorizationRule")]
    class AuthorizationRule: __il::Il2CppObject, contract = AuthorizationRule_Methods {
        fields {
            pub identity: __il::Gc<crate::System::Security::Principal::IdentityReference>,
            pub accessMask: i32,
            pub isInherited: bool,
            pub inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags,
            pub propagationFlags: crate::System::Security::AccessControl::PropagationFlags,
        }
        methods {
            ctor fn New(identity: __il::Gc<crate::System::Security::Principal::IdentityReference>, accessMask: i32, isInherited: bool, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags);
            inst fn _ctor(identity: __il::Gc<crate::System::Security::Principal::IdentityReference>, accessMask: i32, isInherited: bool, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags) = ".ctor";
            inst fn get_AccessMask() -> i32;
        }
    }
}
