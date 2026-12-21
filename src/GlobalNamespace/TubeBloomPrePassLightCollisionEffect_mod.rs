use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffect")]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLightCollisionEffect", feature = "TubeBloomPrePassLightCollisionEffect")]
    class TubeBloomPrePassLightCollisionEffect: crate::UnityEngine::MonoBehaviour {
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
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _hitPointState: bool,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
