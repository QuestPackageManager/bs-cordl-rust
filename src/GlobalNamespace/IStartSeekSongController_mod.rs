use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IStartSeekSongController")]
cordl_type! {
    #[il2cpp("", "IStartSeekSongController", feature = "IStartSeekSongController")]
    interface IStartSeekSongController, contract = IStartSeekSongController_Methods {
        methods {
            virtual(3) fn SeekTo(songTime: f32);
            virtual(2) fn StartSong(offsetTime: f32);
            virtual(1) fn get_songFailedToLoad() -> bool;
            virtual(0) fn get_waitUntilIsReadyToStartTheSong() -> __il::Gc<crate::UnityEngine::WaitUntil>;
        }
    }
}
