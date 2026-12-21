use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AudioClipAsyncLoader")]
cordl_type! {
    #[il2cpp("", "AudioClipAsyncLoader", feature = "AudioClipAsyncLoader")]
    class AudioClipAsyncLoader: __il::Il2CppObject {
        fields {
            pub _cache: __il::Gc<crate::GlobalNamespace::IReferenceCountingCache_2<i32, __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>>>,
            pub _mediaAsyncLoader: __il::Gc<crate::GlobalNamespace::IMediaAsyncLoader>,
        }
        types {
            #[cfg(feature = "AudioClipAsyncLoader+LoadMethodDelegate")]
            pub LoadMethodDelegate = crate::GlobalNamespace::AudioClipAsyncLoader_LoadMethodDelegate;
        }
        methods {
            static fn CreateDefault() -> __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>;
            inst fn GetCacheKey_AudioClip0(audioClip: __il::Gc<crate::UnityEngine::AudioClip>) -> i32 = "GetCacheKey";
            inst fn GetCacheKey_Il2CppString1(audioClipFilePath: __il::Gc<__il::Il2CppString>) -> i32 = "GetCacheKey";
            inst fn Load_AudioClip4(audioClip: __il::Gc<crate::UnityEngine::AudioClip>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>> = "Load";
            inst fn Load_IAssetSongAudioClipProvider1(source: __il::Gc<crate::GlobalNamespace::IAssetSongAudioClipProvider>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>> = "Load";
            inst fn Load_IAssetSongPreviewAudioClipProvider0(source: __il::Gc<crate::GlobalNamespace::IAssetSongPreviewAudioClipProvider>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>> = "Load";
            inst fn Load_IFilePathSongAudioClipProvider3(source: __il::Gc<crate::GlobalNamespace::IFilePathSongAudioClipProvider>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>> = "Load";
            inst fn Load_IFilePathSongPreviewAudioClipProvider2(source: __il::Gc<crate::GlobalNamespace::IFilePathSongPreviewAudioClipProvider>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>> = "Load";
            inst fn Load_Il2CppString5(audioClipFilePath: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>> = "Load";
            inst fn Load_i32_AudioClipAsyncLoader_LoadMethodDelegate6(cacheKey: i32, loadMethodDelegate: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader_LoadMethodDelegate>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>> = "Load";
            static fn LogError(message: __il::Gc<__il::Il2CppString>);
            ctor fn New(cache: __il::Gc<crate::GlobalNamespace::IReferenceCountingCache_2<i32, __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>>>, mediaAsyncLoader: __il::Gc<crate::GlobalNamespace::IMediaAsyncLoader>);
            inst fn Unload_AudioClip4(audioClip: __il::Gc<crate::UnityEngine::AudioClip>) = "Unload";
            inst fn Unload_IAssetSongAudioClipProvider1(source: __il::Gc<crate::GlobalNamespace::IAssetSongAudioClipProvider>) = "Unload";
            inst fn Unload_IAssetSongPreviewAudioClipProvider0(source: __il::Gc<crate::GlobalNamespace::IAssetSongPreviewAudioClipProvider>) = "Unload";
            inst fn Unload_IFilePathSongAudioClipProvider3(source: __il::Gc<crate::GlobalNamespace::IFilePathSongAudioClipProvider>) = "Unload";
            inst fn Unload_IFilePathSongPreviewAudioClipProvider2(source: __il::Gc<crate::GlobalNamespace::IFilePathSongPreviewAudioClipProvider>) = "Unload";
            inst fn Unload_Il2CppString5(audioClipFilePath: __il::Gc<__il::Il2CppString>) = "Unload";
            inst fn Unload_i32_Action_1_6(cacheKey: i32, onDelete: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::AudioClip>>>) = "Unload";
            inst fn _ctor(cache: __il::Gc<crate::GlobalNamespace::IReferenceCountingCache_2<i32, __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>>>, mediaAsyncLoader: __il::Gc<crate::GlobalNamespace::IMediaAsyncLoader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_AudioClipAsyncLoader+LoadMethodDelegate")]
cordl_type! {
    #[il2cpp("", "AudioClipAsyncLoader/LoadMethodDelegate", feature = "AudioClipAsyncLoader+LoadMethodDelegate")]
    class AudioClipAsyncLoader_LoadMethodDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>;
            virtual(13) fn Invoke() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
