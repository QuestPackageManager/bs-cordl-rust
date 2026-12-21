use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Init+BSRuntimePlatform")]
cordl_type! {
    #[il2cpp("BeatSaber.Init", "BSRuntimePlatform", feature = "BeatSaber+Init+BSRuntimePlatform")]
    class BSRuntimePlatform: __il::Il2CppObject {
        methods {
            static fn GetPlatformType() -> crate::BeatSaber::Init::RuntimePlatformType;
            static fn get_IsSteam() -> bool;
        }
    }
}
