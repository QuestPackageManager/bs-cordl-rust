use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayAdditionalInformation")]
cordl_type! {
    #[il2cpp("", "GameplayAdditionalInformation", feature = "GameplayAdditionalInformation")]
    class GameplayAdditionalInformation: __il::Il2CppObject {
        fields {
            pub backButtonText: __il::Gc<__il::Il2CppString>,
            pub useTestNoteCutSoundEffects: bool,
            pub startPaused: bool,
            pub playmodeOptions: crate::GlobalNamespace::PlaymodeOptions,
            pub recordingRelativePath: __il::Gc<__il::Il2CppString>,
            pub recordingPlaybackSettings: __il::Gc<crate::GlobalNamespace::RecordingPlaybackSettings>,
            pub profileSong: bool,
            pub reportDescriptor: __il::Gc<__il::Il2CppString>,
            pub fpfcEnabled: bool,
            pub shouldPauseOnXrStateLoss: bool,
        }
        methods {
            ctor fn New(backButtonText: __il::Gc<__il::Il2CppString>, useTestNoteCutSoundEffects: bool, startPaused: bool, playmodeOptions: crate::GlobalNamespace::PlaymodeOptions, recordingRelativePath: __il::Gc<__il::Il2CppString>, recordingPlaybackSettings: __il::Gc<crate::GlobalNamespace::RecordingPlaybackSettings>, profileSong: bool, reportDescriptor: __il::Gc<__il::Il2CppString>, fpfcEnabled: bool, shouldPauseOnXrStateLoss: bool);
            inst fn _ctor(backButtonText: __il::Gc<__il::Il2CppString>, useTestNoteCutSoundEffects: bool, startPaused: bool, playmodeOptions: crate::GlobalNamespace::PlaymodeOptions, recordingRelativePath: __il::Gc<__il::Il2CppString>, recordingPlaybackSettings: __il::Gc<crate::GlobalNamespace::RecordingPlaybackSettings>, profileSong: bool, reportDescriptor: __il::Gc<__il::Il2CppString>, fpfcEnabled: bool, shouldPauseOnXrStateLoss: bool) = ".ctor";
        }
    }
}
