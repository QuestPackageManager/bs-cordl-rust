use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+EVRSkeletalTransformSpace")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "EVRSkeletalTransformSpace")]
    enum EVRSkeletalTransformSpace: i32 {
        Additive = 2i32,
        Model = 0i32,
        Parent = 1i32,
    }
}
