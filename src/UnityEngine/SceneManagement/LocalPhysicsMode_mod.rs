use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SceneManagement+LocalPhysicsMode")]
cordl_type! {
    #[il2cpp("UnityEngine.SceneManagement", "LocalPhysicsMode")]
    enum LocalPhysicsMode: i32 {
        None = 0i32,
        Physics2D = 1i32,
        Physics3D = 2i32,
    }
}
