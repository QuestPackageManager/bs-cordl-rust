use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+BindingInheritanceMethods")]
cordl_type! {
    #[il2cpp("Zenject", "BindingInheritanceMethods")]
    enum BindingInheritanceMethods: i32 {
        CopyDirectOnly = 2i32,
        CopyIntoAll = 1i32,
        MoveDirectOnly = 4i32,
        MoveIntoAll = 3i32,
        None = 0i32,
    }
}
