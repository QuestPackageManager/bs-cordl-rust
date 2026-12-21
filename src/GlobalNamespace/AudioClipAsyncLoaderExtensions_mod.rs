use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioClipAsyncLoaderExtensions")]
cordl_type! {
    #[il2cpp("", "AudioClipAsyncLoaderExtensions", feature = "AudioClipAsyncLoaderExtensions")]
    class AudioClipAsyncLoaderExtensions: __il::Il2CppObject {
        methods {
            static fn LoadPreview(asyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>;
            static fn LoadSong(asyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>;
            static fn UnloadPreview(_cordl__: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            static fn UnloadSong(asyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, beatmapLevelData: __il::Gc<crate::GlobalNamespace::IBeatmapLevelData>);
        }
    }
}
