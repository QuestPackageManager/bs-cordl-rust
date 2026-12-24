use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+AccessRule")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "AccessRule", feature = "System+Security+AccessControl+AccessRule")]
    class AccessRule: crate::System::Security::AccessControl::AuthorizationRule, contract = AccessRule_Methods {
        fields {
            pub _cordl_type: crate::System::Security::AccessControl::AccessControlType,
        }
        methods {
            ctor fn New(identity: __il::Gc<crate::System::Security::Principal::IdentityReference>, accessMask: i32, isInherited: bool, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags, _cordl_type: crate::System::Security::AccessControl::AccessControlType);
            inst fn _ctor(identity: __il::Gc<crate::System::Security::Principal::IdentityReference>, accessMask: i32, isInherited: bool, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags, _cordl_type: crate::System::Security::AccessControl::AccessControlType) = ".ctor";
            inst fn get_AccessControlType() -> crate::System::Security::AccessControl::AccessControlType;
        }
    }
}
