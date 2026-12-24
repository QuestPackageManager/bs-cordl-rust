use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalActiveCenterRingLightsController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActiveCenterRingLightsController", feature = "MultiplayerLocalActiveCenterRingLightsController")]
    class MultiplayerLocalActiveCenterRingLightsController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _verticalLinePositions: __il::Gc<__il::Il2CppArray<f32>>,
            pub _horizontalLines: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _centerResizeController: __il::Gc<crate::GlobalNamespace::MultiplayerCenterResizeController>,
            pub _layoutProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLayoutProvider>,
            pub _beatmapObjectSpawnCenter: __il::Gc<crate::GlobalNamespace::BeatmapObjectSpawnCenter>,
            pub _edgeDistanceFromCenterCalculated: bool,
            pub _spawnCenterDistanceFound: bool,
        }
        methods {
            inst fn HandleEdgeDistanceFromCenterWasCalculated(constructEdgeDistanceFromCenter: f32);
            inst fn HandleSpawnCenterDistanceWasFound(spawnCenterDistance: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Resize();
            inst fn Start();
            inst fn TryResize();
            inst fn _ctor() = ".ctor";
        }
    }
}
