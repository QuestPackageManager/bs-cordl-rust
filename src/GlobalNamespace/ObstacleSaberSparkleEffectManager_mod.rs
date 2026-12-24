use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObstacleSaberSparkleEffectManager")]
cordl_type! {
    #[il2cpp("", "ObstacleSaberSparkleEffectManager", feature = "ObstacleSaberSparkleEffectManager")]
    class ObstacleSaberSparkleEffectManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _obstacleSaberSparkleEffectPrefab: __il::Gc<crate::GlobalNamespace::ObstacleSaberSparkleEffect>,
            pub _rumblePreset: __il::Gc<crate::BeatSaber::Haptics::HapticPresetSO>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>,
            pub _hapticFeedbackManager: __il::Gc<crate::BeatSaber::Haptics::HapticFeedbackManager>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _sabers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::Saber>>>,
            pub _effects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::ObstacleSaberSparkleEffect>>>,
            pub sparkleEffectDidStartEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::SaberType>>,
            pub sparkleEffectDidEndEvent: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::SaberType>>,
        }
        types {
            #[cfg(feature = "ObstacleSaberSparkleEffectManager+BoxSideRotations")]
            pub BoxSideRotations = crate::GlobalNamespace::ObstacleSaberSparkleEffectManager_BoxSideRotations;
        }
        methods {
            static fn FindBoxSurfaceRotation(bounds: __il::ByRef<crate::UnityEngine::Bounds>, position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Quaternion;
            static fn IntersectBounds(bounds: crate::UnityEngine::Bounds, start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3) -> bool;
            static fn IntersectBoxSurfacePose(bounds: __il::ByRef<crate::UnityEngine::Bounds>, start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3, hit: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool;
            static fn IntersectBoxSurfacePosition(bounds: __il::ByRef<crate::UnityEngine::Bounds>, start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3, hit: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            static fn IntersectSaberWithObstacles(saber: __il::Gc<crate::GlobalNamespace::Saber>, obstacles: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::ObstacleController>>>, intersectObstacleSurface: __il::ByRefMut<bool>, hit: __il::ByRefMut<crate::UnityEngine::Pose>) -> bool;
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_sparkleEffectDidEndEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::SaberType>>);
            inst fn add_sparkleEffectDidStartEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::SaberType>>);
            inst fn remove_sparkleEffectDidEndEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::SaberType>>);
            inst fn remove_sparkleEffectDidStartEvent(value: __il::Gc<crate::System::Action_1<crate::GlobalNamespace::SaberType>>);
        }
    }
}
#[cfg(feature = "cordl_class_ObstacleSaberSparkleEffectManager+BoxSideRotations")]
cordl_type! {
    #[il2cpp("", "ObstacleSaberSparkleEffectManager/BoxSideRotations", feature = "ObstacleSaberSparkleEffectManager+BoxSideRotations")]
    class ObstacleSaberSparkleEffectManager_BoxSideRotations: __il::Il2CppObject {}
}
