use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongSelectionMode")]
cordl_type! {
    #[il2cpp("", "SongSelectionMode")]
    enum SongSelectionMode: i32 {
        OwnerPicks = 2i32,
        Random = 1i32,
        RandomPlayerPicks = 3i32,
        Vote = 0i32,
    }
}
