use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IFilePathSongPreviewAudioClipProvider")]
cordl_type! {
    #[il2cpp("", "IFilePathSongPreviewAudioClipProvider", feature = "IFilePathSongPreviewAudioClipProvider")]
    interface IFilePathSongPreviewAudioClipProvider, contract = IFilePathSongPreviewAudioClipProvider_Methods {
        methods {
            virtual(0) fn get_songPreviewAudioClipPath() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
