use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Init+Generated+GameBuildInfo")]
cordl_type! {
    #[il2cpp("BeatSaber.Init.Generated", "GameBuildInfo", feature = "BeatSaber+Init+Generated+GameBuildInfo")]
    class GameBuildInfo: __il::Il2CppObject {
        consts {
            kDefaultPlatformVersion: &'static str = "1390";
            kPreReleaseLabel: &'static str = "";
            kPreReleasePrefix: crate::BeatSaber::Init::GameVersion_PreReleasePrefix = <crate::BeatSaber::Init::GameVersion_PreReleasePrefix>::ReleaseCandidate;
        }
    }
}
