use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+DirectorySecurity")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "DirectorySecurity", feature = "System+Security+AccessControl+DirectorySecurity")]
    class DirectorySecurity: crate::System::Security::AccessControl::FileSystemSecurity {
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, includeSections: crate::System::Security::AccessControl::AccessControlSections) = ".ctor";
        }
    }
}
