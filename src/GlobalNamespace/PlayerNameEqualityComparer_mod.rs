use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerNameEqualityComparer")]
cordl_type! {
    #[il2cpp("", "PlayerNameEqualityComparer", feature = "PlayerNameEqualityComparer")]
    class PlayerNameEqualityComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<__il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_LeaderboardScore>>,
        }
        methods {
            inst fn Equals(x: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_LeaderboardScore>, y: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_LeaderboardScore>) -> bool;
            inst fn GetHashCode(obj: __il::Gc<crate::GlobalNamespace::PlatformLeaderboardsModel_LeaderboardScore>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
