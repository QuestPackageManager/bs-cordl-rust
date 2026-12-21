use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+GameMode")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "GameMode")]
    enum GameMode: i32 {
        Editor = 2i32,
        Simple = 0i32,
        Solo = 1i32,
        Test = 3i32,
    }
}
