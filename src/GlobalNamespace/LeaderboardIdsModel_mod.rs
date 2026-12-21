use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LeaderboardIdsModel")]
cordl_type! {
    #[il2cpp("", "LeaderboardIdsModel", feature = "LeaderboardIdsModel")]
    class LeaderboardIdsModel: __il::Il2CppObject {
        fields {
            pub _leaderboardIds: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(idsMaps: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>>>);
            inst fn TryGetPlatformLeaderboardId(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, platformLeaderboardId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn _ctor(idsMaps: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>>>) = ".ctor";
        }
    }
}
