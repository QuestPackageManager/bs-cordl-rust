use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalLeaderboardsSettingsSO")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardsSettingsSO", feature = "LocalLeaderboardsSettingsSO")]
    class LocalLeaderboardsSettingsSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _maxNumberOfScoresInLeaderboard: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_maxNumberOfScoresInLeaderboard() -> i32;
            inst fn set_maxNumberOfScoresInLeaderboard(value: i32);
        }
    }
}
