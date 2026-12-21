use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameStateType")]
cordl_type! {
    #[il2cpp("", "GameStateType")]
    enum GameStateType: i32 {
        EmptyServer = 0i32,
        RunningLevel = 3i32,
        SelectingLevel = 1i32,
        StartingLevel = 2i32,
    }
}
