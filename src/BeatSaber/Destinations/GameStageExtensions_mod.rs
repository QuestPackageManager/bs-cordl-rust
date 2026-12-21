use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+GameStageExtensions")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "GameStageExtensions", feature = "BeatSaber+Destinations+GameStageExtensions")]
    class GameStageExtensions: __il::Il2CppObject {
        methods {
            static fn RequiresShaderWarmup(stage: crate::BeatSaber::Destinations::DestinationTarget) -> bool;
        }
    }
}
