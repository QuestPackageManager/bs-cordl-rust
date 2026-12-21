use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+IAvatarVisualDataProvider")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "IAvatarVisualDataProvider", feature = "BeatSaber+AvatarCore+IAvatarVisualDataProvider")]
    interface IAvatarVisualDataProvider {
        methods {
            virtual(0) fn get_avatarsData() -> crate::GlobalNamespace::MultiplayerAvatarsData;
        }
    }
}
