use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameSongController")]
cordl_type! {
    #[il2cpp("", "GameSongController", feature = "GameSongController")]
    class GameSongController: crate::GlobalNamespace::SongController, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IStartSeekSongController,
        }
        fields {
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _failAudioPitchGainEffect: __il::Gc<crate::GlobalNamespace::AudioPitchGainEffect>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapCallbacksUpdater: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksUpdater>,
            pub _songDidFinish: bool,
        }
        methods {
            inst fn FailStopSong();
            inst fn LateUpdate();
            ctor fn New();
            virtual(5) fn PauseSong();
            virtual(6) fn ResumeSong();
            inst fn SeekTo(songTime: f32);
            inst fn StartSong(songTimeOffset: f32);
            virtual(4) fn StopSong();
            inst fn _FailStopSong_b__16_0() = "<FailStopSong>b__16_0";
            inst fn _ctor() = ".ctor";
            inst fn get_songFailedToLoad() -> bool;
            inst fn get_songLength() -> f32;
            inst fn get_waitUntilIsReadyToStartTheSong() -> __il::Gc<crate::UnityEngine::WaitUntil>;
        }
    }
}
