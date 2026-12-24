use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberTrail")]
cordl_type! {
    #[il2cpp("", "SaberTrail", feature = "SaberTrail")]
    class SaberTrail: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _determinismConfig: __il::Gc<crate::GlobalNamespace::DeterminismConfig>,
            pub _trailRendererPrefab: __il::Gc<crate::GlobalNamespace::SaberTrailRenderer>,
            pub _trailDuration: f32,
            pub _samplingFrequency: i32,
            pub _granularity: i32,
            pub _whiteSectionMaxDuration: f32,
            pub _colorOverwrite: bool,
            pub _forcedColor: crate::UnityEngine::Color,
            pub _color: crate::UnityEngine::Color,
            pub _movementData: __il::Gc<crate::GlobalNamespace::IBladeMovementData>,
            pub _saberType: crate::GlobalNamespace::SaberType,
            pub _lastTrailElementTime: f32,
            pub _trailRenderer: __il::Gc<crate::GlobalNamespace::SaberTrailRenderer>,
            pub _trailElementCollection: __il::Gc<crate::GlobalNamespace::TrailElementCollection>,
            pub _sampleStep: f32,
            pub _framesPassed: i32,
            pub _lastZScale: f32,
            pub _framesToScaleCheck: i32,
            pub _inited: bool,
        }
        consts {
            kIgnoredFramesCount: i32 = 4i32;
            kScaleCheckFramesInterval: i32 = 10i32;
            kSnapshotCapacityMargin: i32 = 3i32;
        }
        methods {
            inst fn ApplyRenderOrder(isDeterministic: bool);
            inst fn GetTrailWidth(lastAddedData: crate::GlobalNamespace::BladeMovementDataElement) -> f32;
            inst fn HandleDeterminismSet(isDeterministic: bool);
            inst fn Init();
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnDrawGizmosSelected();
            inst fn OnEnable();
            inst fn ResetTrailData();
            inst fn Setup(color: crate::UnityEngine::Color, movementData: __il::Gc<crate::GlobalNamespace::IBladeMovementData>, saberType: crate::GlobalNamespace::SaberType);
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
