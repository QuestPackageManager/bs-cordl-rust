use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectSpawnCenter")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectSpawnCenter", feature = "BeatmapObjectSpawnCenter")]
    class BeatmapObjectSpawnCenter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _distances: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnCenter_PlayerCountToDistance>>>,
            pub _defaultDistnace: f32,
            pub spawnCenterDistanceWasFoundEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub _spawnCenterDistanceWasFound: bool,
            pub _spawnCenterDistance: f32,
        }
        types {
            #[cfg(feature = "BeatmapObjectSpawnCenter+PlayerCountToDistance")]
            pub PlayerCountToDistance = crate::GlobalNamespace::BeatmapObjectSpawnCenter_PlayerCountToDistance;
        }
        methods {
            inst fn CalculateSpawnCenterPosition(numberOfPlayers: i32) -> f32;
            ctor fn New();
            inst fn ReportAndSaveSpawnCenterDistance(distance: f32);
            inst fn _ctor() = ".ctor";
            inst fn add_spawnCenterDistanceWasFoundEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn get_spawnCenterDistance() -> f32;
            inst fn get_spawnCenterDistanceWasFound() -> bool;
            inst fn remove_spawnCenterDistanceWasFoundEvent(value: __il::Gc<crate::System::Action_1<f32>>);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapObjectSpawnCenter+PlayerCountToDistance")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectSpawnCenter/PlayerCountToDistance", feature = "BeatmapObjectSpawnCenter+PlayerCountToDistance")]
    class BeatmapObjectSpawnCenter_PlayerCountToDistance: __il::Il2CppObject {
        fields {
            pub _playerCount: i32,
            pub _distance: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_distance() -> f32;
            inst fn get_playerCount() -> i32;
        }
    }
}
