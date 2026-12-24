use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StretchableObstacle")]
cordl_type! {
    #[il2cpp("", "StretchableObstacle", feature = "StretchableObstacle")]
    class StretchableObstacle: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _edgeSize: f32,
            pub _coreOffset: crate::UnityEngine::Vector3,
            pub _addColorMultiplier: f32,
            pub _obstacleCoreLerpToWhiteFactor: f32,
            pub _fakeGlowOffset: crate::UnityEngine::Vector3,
            pub _obstacleCore: __il::Gc<crate::UnityEngine::Transform>,
            pub _materialPropertyBlockControllers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>>>,
            pub _obstacleFrame: __il::Gc<crate::GlobalNamespace::ParametricBoxFrameController>,
            pub _obstacleFakeGlow: __il::Gc<crate::GlobalNamespace::ParametricBoxFakeGlowController>,
            pub _manualUVOffsetMultiplier: f32,
            pub _bounds: crate::UnityEngine::Bounds,
        }
        methods {
            inst fn CalculateObstacleTransformProperties(width: f32, height: f32, length: f32, localPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, _cordl_size: __il::ByRefMut<crate::UnityEngine::Vector3>, scale: __il::ByRefMut<crate::UnityEngine::Vector3>);
            ctor fn New();
            inst fn OnValidate();
            inst fn SetAllProperties(width: f32, height: f32, length: f32, color: crate::UnityEngine::Color, manualUvOffset: f32);
            inst fn SetObstacleCoreTransformProperties(localPosition: crate::UnityEngine::Vector3, _cordl_size: crate::UnityEngine::Vector3, scale: crate::UnityEngine::Vector3);
            inst fn SetSizeAndOffset(width: f32, height: f32, length: f32, offset: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_bounds() -> crate::UnityEngine::Bounds;
        }
    }
}
