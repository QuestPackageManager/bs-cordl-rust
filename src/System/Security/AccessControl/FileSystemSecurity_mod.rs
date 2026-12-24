use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+FileSystemSecurity")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "FileSystemSecurity", feature = "System+Security+AccessControl+FileSystemSecurity")]
    class FileSystemSecurity: crate::System::Security::AccessControl::NativeObjectSecurity, contract = FileSystemSecurity_Methods {
        methods {
            inst fn AccessRuleFactory(identityReference: __il::Gc<crate::System::Security::Principal::IdentityReference>, accessMask: i32, isInherited: bool, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags, _cordl_type: crate::System::Security::AccessControl::AccessControlType) -> __il::Gc<crate::System::Security::AccessControl::AccessRule>;
            ctor fn New(isContainer: bool, name: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections);
            inst fn _ctor(isContainer: bool, name: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections) = ".ctor";
        }
    }
}
