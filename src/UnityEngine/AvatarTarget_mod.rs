use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AvatarTarget")]
cordl_type! {
    #[il2cpp("UnityEngine", "AvatarTarget")]
    enum AvatarTarget: i32 {
        Body = 1i32,
        LeftFoot = 2i32,
        LeftHand = 4i32,
        RightFoot = 3i32,
        RightHand = 5i32,
        Root = 0i32,
    }
}
