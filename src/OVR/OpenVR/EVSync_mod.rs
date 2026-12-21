use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVSync")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVSync")]
    enum EVSync: i32 {
        NoWaitRender = 2i32,
        None = 0i32,
        WaitRender = 1i32,
    }
}
