use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+AccessControl+PropagationFlags")]
cordl_type! {
    #[il2cpp("System.Security.AccessControl", "PropagationFlags")]
    enum PropagationFlags: i32 {
        InheritOnly = 2i32,
        NoPropagateInherit = 1i32,
        None = 0i32,
    }
}
