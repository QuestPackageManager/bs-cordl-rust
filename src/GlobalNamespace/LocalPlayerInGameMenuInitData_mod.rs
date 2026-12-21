use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalPlayerInGameMenuInitData")]
cordl_type! {
    #[il2cpp("", "LocalPlayerInGameMenuInitData", feature = "LocalPlayerInGameMenuInitData")]
    class LocalPlayerInGameMenuInitData: __il::Il2CppObject {
        fields {
            pub beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub hasSong: bool,
        }
        methods {
            ctor fn New(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, hasSong: bool);
            inst fn _ctor(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, hasSong: bool) = ".ctor";
        }
    }
}
