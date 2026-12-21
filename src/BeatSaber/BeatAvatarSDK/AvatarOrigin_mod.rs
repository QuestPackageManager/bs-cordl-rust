use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarOrigin")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarOrigin")]
    enum AvatarOrigin: i32 {
        Account = 2i32,
        Generated = 1i32,
        Player = 0i32,
    }
}
