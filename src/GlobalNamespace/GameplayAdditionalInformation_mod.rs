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
        }
        methods {
            ctor fn New(backButtonText: __il::Gc<__il::Il2CppString>, useTestNoteCutSoundEffects: bool, startPaused: bool, playmodeOptions: crate::GlobalNamespace::PlaymodeOptions, recordingRelativePath: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(backButtonText: __il::Gc<__il::Il2CppString>, useTestNoteCutSoundEffects: bool, startPaused: bool, playmodeOptions: crate::GlobalNamespace::PlaymodeOptions, recordingRelativePath: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
