use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+SelectedProfile")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "SelectedProfile", feature = "BeatSaber+Settings+SelectedProfile")]
    struct SelectedProfile {
        fields {
            pub builtIn: bool,
            pub index: i32,
        }
    }
}
