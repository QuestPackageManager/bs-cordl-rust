use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SceneType")]
cordl_type! {
    #[il2cpp("", "SceneType")]
    enum SceneType: i32 {
        Game = 2i32,
        Menu = 1i32,
        Undefined = 0i32,
    }
}
