use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SceneManagement+LoadSceneMode")]
cordl_type! {
    #[il2cpp("UnityEngine.SceneManagement", "LoadSceneMode")]
    enum LoadSceneMode: i32 {
        Additive = 1i32,
        Single = 0i32,
    }
}
