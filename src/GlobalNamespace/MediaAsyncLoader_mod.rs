use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MediaAsyncLoader")]
cordl_type! {
    #[il2cpp("", "MediaAsyncLoader", feature = "MediaAsyncLoader")]
    class MediaAsyncLoader: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IMediaAsyncLoader,
        }
        methods {
            static fn LoadAudioClipAsync(filePath: __il::Gc<__il::Il2CppString>, streamAudio: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>;
            inst fn LoadAudioClipFromFilePathAsync(filePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>;
            static fn LoadSpriteAsync(path: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>;
            static fn LoadTextureAsync(path: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Texture2D>>>;
            static fn LoadWebpage(uri: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            static fn Log(message: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
