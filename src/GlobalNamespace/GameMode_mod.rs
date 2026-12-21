use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameMode")]
cordl_type! {
    #[il2cpp("", "GameMode")]
    enum GameMode: i32 {
        Campaign = 3i32,
        Development = 5i32,
        Multiplayer = 2i32,
        Party = 4i32,
        Practice = 1i32,
        Solo = 0i32,
    }
}
