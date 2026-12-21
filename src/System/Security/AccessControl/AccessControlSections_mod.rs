use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+AccessControlSections")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "AccessControlSections")]
    enum AccessControlSections: i32 {
        Access = 2i32,
        All = 15i32,
        Audit = 1i32,
        Group = 8i32,
        None = 0i32,
        Owner = 4i32,
    }
}
