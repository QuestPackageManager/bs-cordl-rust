use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JetBrains+Annotations+ImplicitUseTargetFlags")]
cordl_type! {
    #[il2cpp("JetBrains.Annotations", "ImplicitUseTargetFlags")]
    enum ImplicitUseTargetFlags: i32 {
        Default = 1i32,
        Members = 2i32,
        WithMembers = 3i32,
        ;
        Itself = Default,
    }
}
