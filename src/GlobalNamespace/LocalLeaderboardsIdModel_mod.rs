use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalLeaderboardsIdModel")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardsIdModel", feature = "LocalLeaderboardsIdModel")]
    class LocalLeaderboardsIdModel: __il::Il2CppObject {
        methods {
            static fn GetLocalLeaderboardID(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
