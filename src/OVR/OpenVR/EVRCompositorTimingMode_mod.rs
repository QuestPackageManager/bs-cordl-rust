use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRCompositorTimingMode")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRCompositorTimingMode")]
    enum EVRCompositorTimingMode: i32 {
        Explicit_ApplicationPerformsPostPresentHandoff = 2i32,
        Explicit_RuntimePerformsPostPresentHandoff = 1i32,
        Implicit = 0i32,
    }
}
