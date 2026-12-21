use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+InheritanceFlags")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "InheritanceFlags")]
    enum InheritanceFlags: i32 {
        ContainerInherit = 1i32,
        None = 0i32,
        ObjectInherit = 2i32,
    }
}
