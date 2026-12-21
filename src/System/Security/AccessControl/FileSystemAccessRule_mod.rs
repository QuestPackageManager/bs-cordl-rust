use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+FileSystemAccessRule")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "FileSystemAccessRule", feature = "System+Security+AccessControl+FileSystemAccessRule")]
    class FileSystemAccessRule: crate::System::Security::AccessControl::AccessRule {
        methods {
            ctor fn New(identity: __il::Gc<crate::System::Security::Principal::IdentityReference>, fileSystemRights: crate::System::Security::AccessControl::FileSystemRights, isInherited: bool, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags, _cordl_type: crate::System::Security::AccessControl::AccessControlType);
            inst fn _ctor(identity: __il::Gc<crate::System::Security::Principal::IdentityReference>, fileSystemRights: crate::System::Security::AccessControl::FileSystemRights, isInherited: bool, inheritanceFlags: crate::System::Security::AccessControl::InheritanceFlags, propagationFlags: crate::System::Security::AccessControl::PropagationFlags, _cordl_type: crate::System::Security::AccessControl::AccessControlType) = ".ctor";
            inst fn get_FileSystemRights() -> crate::System::Security::AccessControl::FileSystemRights;
        }
    }
}
