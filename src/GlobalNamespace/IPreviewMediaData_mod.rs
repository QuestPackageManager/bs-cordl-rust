use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IPreviewMediaData")]
cordl_type! {
    #[il2cpp("", "IPreviewMediaData", feature = "IPreviewMediaData")]
    interface IPreviewMediaData, contract = IPreviewMediaData_Methods {
        methods {
            virtual(0) fn GetCoverSpriteAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::Sprite>>>;
            virtual(1) fn GetPreviewAudioClip() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::UnityEngine::AudioClip>>>;
            virtual(3) fn UnloadCoverSprite();
            virtual(2) fn UnloadPreviewAudioClip();
        }
    }
}
