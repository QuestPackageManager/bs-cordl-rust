use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffect")]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLightCollisionEffect", feature = "TubeBloomPrePassLightCollisionEffect")]
    class TubeBloomPrePassLightCollisionEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _tubeBloomPrePassLight: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub _environmentLayerMask: crate::UnityEngine::LayerMask,
            pub _useScale: bool,
            pub _scaleTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _showHitPoint: bool,
            pub _hitPointGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _hitPointTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _hitPointLightWithId: __il::Gc<crate::GlobalNamespace::InstancedMaterialLightWithId>,
            pub _hitPointDistanceToAlphaCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _effectUpdater: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _hitPointState: bool,
        }
        methods {
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn Start();
            inst fn UpdateExternal(hit: bool, normalizedHitDistance: f32);
            inst fn _ctor() = ".ctor";
            inst fn get_EffectTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_EnvironmentLayerMask() -> i32;
            inst fn get_HitPointTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_MaxLength() -> f32;
            inst fn get_NeedsUpdate() -> bool;
            inst fn get_ScaleTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn get_ShowHitPoint() -> bool;
            inst fn get_UseScale() -> bool;
        }
    }
}
