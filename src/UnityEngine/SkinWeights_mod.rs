use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SkinWeights")]
cordl_type! {
    #[il2cpp("UnityEngine", "SkinWeights")]
    enum SkinWeights: i32 {
        FourBones = 4i32,
        None = 0i32,
        OneBone = 1i32,
        TwoBones = 2i32,
        Unlimited = 255i32,
    }
}
