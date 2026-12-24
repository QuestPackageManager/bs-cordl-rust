use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LeaderboardIdsSO")]
cordl_type! {
    #[il2cpp("", "LeaderboardIdsSO", feature = "LeaderboardIdsSO")]
    class LeaderboardIdsSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ILeaderboardIdContainer,
        }
        fields {
            pub _leaderboardIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LeaderboardIdsSO_LeaderboardIdData>>>,
        }
        types {
            #[cfg(feature = "LeaderboardIdsSO+LeaderboardIdData")]
            pub LeaderboardIdData = crate::GlobalNamespace::LeaderboardIdsSO_LeaderboardIdData;
        }
        methods {
            inst fn Add(difficultyBeatmapId: __il::Gc<__il::Il2CppString>, platformLeaderboardId: __il::Gc<__il::Il2CppString>);
            inst fn ILeaderboardIdContainer_get_leaderboardIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ILeaderboardIdData>>> = "ILeaderboardIdContainer.get_leaderboardIds";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_leaderboardIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LeaderboardIdsSO_LeaderboardIdData>>>;
            inst fn set_leaderboardIds(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::LeaderboardIdsSO_LeaderboardIdData>>>);
        }
    }
}
#[cfg(feature = "cordl_class_LeaderboardIdsSO+LeaderboardIdData")]
cordl_type! {
    #[il2cpp("", "LeaderboardIdsSO/LeaderboardIdData", feature = "LeaderboardIdsSO+LeaderboardIdData")]
    class LeaderboardIdsSO_LeaderboardIdData: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::ILeaderboardIdData,
        }
        fields {
            pub _difficultyBeatmapId: __il::Gc<__il::Il2CppString>,
            pub _platformLeaderboardId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(difficultyBeatmapId: __il::Gc<__il::Il2CppString>, platformLeaderboardId: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(difficultyBeatmapId: __il::Gc<__il::Il2CppString>, platformLeaderboardId: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_difficultyBeatmapId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_platformLeaderboardId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
