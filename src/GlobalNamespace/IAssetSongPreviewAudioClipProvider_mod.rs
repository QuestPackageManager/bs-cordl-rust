use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IAssetSongPreviewAudioClipProvider")]
cordl_type! {
    #[il2cpp("", "IAssetSongPreviewAudioClipProvider", feature = "IAssetSongPreviewAudioClipProvider")]
    interface IAssetSongPreviewAudioClipProvider, contract = IAssetSongPreviewAudioClipProvider_Methods {
        methods {
            virtual(0) fn get_songPreviewAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
        }
    }
}
