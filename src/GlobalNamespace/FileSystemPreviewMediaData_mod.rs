use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FileSystemPreviewMediaData")]
cordl_type! {
    #[il2cpp("", "FileSystemPreviewMediaData", feature = "FileSystemPreviewMediaData")]
    class FileSystemPreviewMediaData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPreviewMediaData,
        }
        fields {
            pub _spriteAsyncLoader: __il::Gc<crate::GlobalNamespace::SpriteAsyncLoader>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub _coverSpritePath: __il::Gc<__il::Il2CppString>,
            pub _previewAudioClipPath: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn GetCoverSpriteAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>;
            inst fn GetPreviewAudioClip() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>;
            ctor fn New(spriteAsyncLoader: __il::Gc<crate::GlobalNamespace::SpriteAsyncLoader>, audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, rootPath: __il::Gc<__il::Il2CppString>, coverSpritePath: __il::Gc<__il::Il2CppString>, previewAudioClipPath: __il::Gc<__il::Il2CppString>);
            inst fn UnloadCoverSprite();
            inst fn UnloadPreviewAudioClip();
            inst fn _ctor(spriteAsyncLoader: __il::Gc<crate::GlobalNamespace::SpriteAsyncLoader>, audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>, rootPath: __il::Gc<__il::Il2CppString>, coverSpritePath: __il::Gc<__il::Il2CppString>, previewAudioClipPath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
