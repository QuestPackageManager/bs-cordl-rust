use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SpawnLaserAnimation")]
cordl_type! {
    #[il2cpp("", "SpawnLaserAnimation", feature = "SpawnLaserAnimation")]
    class SpawnLaserAnimation: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _centerThresholdTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _horizontalLasersTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _leftHorizontalLaser: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _rightHorizontalLaser: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _normalizedDistance: f32,
            pub _alphaMultiplier: f32,
            pub _laserLength: f32,
            pub _centerDistance: f32,
            pub _initialized: bool,
        }
        methods {
            inst fn InitIfNeeded();
            inst fn LateUpdate();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
