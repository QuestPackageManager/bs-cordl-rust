use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TrackLaneRingsManager")]
cordl_type! {
    #[il2cpp("", "TrackLaneRingsManager", feature = "TrackLaneRingsManager")]
    class TrackLaneRingsManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _trackLaneRingPrefab: __il::Gc<crate::GlobalNamespace::TrackLaneRing>,
            pub _ringCount: i32,
            pub _ringPositionStep: f32,
            pub _spawnAsChildren: bool,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _environmentContext: crate::GlobalNamespace::EnvironmentContext,
            pub _audioTimeSyncController: __il::Gc<crate::GlobalNamespace::AudioTimeSyncController>,
            pub _rings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TrackLaneRing>>>,
        }
        methods {
            inst fn FixedUpdate();
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDrawGizmosSelected();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_Rings() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TrackLaneRing>>>;
            inst fn get_ringPositionStep() -> f32;
        }
    }
}
