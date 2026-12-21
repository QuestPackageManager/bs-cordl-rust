use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentContext")]
cordl_type! {
    #[il2cpp("", "EnvironmentContext")]
    enum EnvironmentContext: i32 {
        BeatmapEditor = 1i32,
        Gameplay = 0i32,
    }
}
