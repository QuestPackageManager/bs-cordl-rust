use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+FileSecurity")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "FileSecurity", feature = "System+Security+AccessControl+FileSecurity")]
    class FileSecurity: crate::System::Security::AccessControl::FileSystemSecurity {
        methods {
            ctor fn New(fileName: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections);
            inst fn _ctor(fileName: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections) = ".ctor";
        }
    }
}
