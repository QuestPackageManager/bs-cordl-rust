use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IAssetSongAudioClipProvider")]
cordl_type! {
    #[il2cpp("", "IAssetSongAudioClipProvider", feature = "IAssetSongAudioClipProvider")]
    interface IAssetSongAudioClipProvider, contract = IAssetSongAudioClipProvider_Methods {
        methods {
            virtual(0) fn get_songAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
        }
    }
}
