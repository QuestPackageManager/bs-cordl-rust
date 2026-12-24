use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IFilePathSongAudioClipProvider")]
cordl_type! {
    #[il2cpp("", "IFilePathSongAudioClipProvider", feature = "IFilePathSongAudioClipProvider")]
    interface IFilePathSongAudioClipProvider, contract = IFilePathSongAudioClipProvider_Methods {
        methods {
            virtual(0) fn get_songAudioClipPath() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
