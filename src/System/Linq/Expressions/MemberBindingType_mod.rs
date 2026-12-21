use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MemberBindingType")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MemberBindingType")]
    enum MemberBindingType: i32 {
        Assignment = 0i32,
        ListBinding = 2i32,
        MemberBinding = 1i32,
    }
}
