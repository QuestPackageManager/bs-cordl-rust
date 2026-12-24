use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongTimeSyncedVideoPlayer")]
cordl_type! {
    #[il2cpp("", "SongTimeSyncedVideoPlayer", feature = "SongTimeSyncedVideoPlayer")]
    class SongTimeSyncedVideoPlayer: crate::GlobalNamespace::LightWithIdMonoBehaviour, marker = UnityObject {
        fields {
            pub _videoPlayer: __il::Gc<crate::UnityEngine::Video::VideoPlayer>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>,
            pub _environmentContext: crate::GlobalNamespace::EnvironmentContext,
            pub _color: crate::UnityEngine::Color,
            pub _waitForDependenciesAndPlayCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
        }
        methods {
            virtual(11) fn ColorWasSet(color: crate::UnityEngine::Color);
            inst fn HandleGamePauseDidPause();
            inst fn HandleGamePauseDidResume();
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetSpriteAndStopVideo(sprite: __il::Gc<crate::UnityEngine::Sprite>);
            inst fn SetVideoClip(videoClip: __il::Gc<crate::UnityEngine::Video::VideoClip>);
            virtual(13) fn Start();
            inst fn StopVideoPlayer();
            inst fn Update();
            inst fn WaitForDependenciesAndPlay() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _WaitForDependenciesAndPlay_b__20_0() -> bool = "<WaitForDependenciesAndPlay>b__20_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
