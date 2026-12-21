use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StaticPreviewMediaData")]
cordl_type! {
    #[il2cpp("", "StaticPreviewMediaData", feature = "StaticPreviewMediaData")]
    class StaticPreviewMediaData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IPreviewMediaData,
        }
        fields {
            pub _coverSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _previewAudioClip: __il::Gc<crate::UnityEngine::AudioClip>,
        }
        methods {
            inst fn GetCoverSpriteAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>;
            inst fn GetPreviewAudioClip() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>;
            ctor fn New(coverSprite: __il::Gc<crate::UnityEngine::Sprite>, previewAudioClip: __il::Gc<crate::UnityEngine::AudioClip>);
            inst fn UnloadCoverSprite();
            inst fn UnloadPreviewAudioClip();
            inst fn _ctor(coverSprite: __il::Gc<crate::UnityEngine::Sprite>, previewAudioClip: __il::Gc<crate::UnityEngine::AudioClip>) = ".ctor";
        }
    }
}
