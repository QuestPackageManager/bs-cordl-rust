use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TubeBloomPrePassLightReflectionEffect")]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLightReflectionEffect", feature = "TubeBloomPrePassLightReflectionEffect")]
    class TubeBloomPrePassLightReflectionEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _mainTubeBloomPrePassLight: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLightReflectionEffect_TubeBloomPrePassLightWithHitPoint>,
            pub _tubeBloomPrePassLightBounces: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLightReflectionEffect_TubeBloomPrePassLightWithHitPoint>>>,
            pub _environmentLayerMask: crate::UnityEngine::LayerMask,
            pub _environmentCollisionRepository: __il::Gc<crate::GlobalNamespace::EnvironmentCollisionRepository>,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        types {
            #[cfg(feature = "TubeBloomPrePassLightReflectionEffect+TubeBloomPrePassLightWithHitPoint")]
            pub TubeBloomPrePassLightWithHitPoint = crate::GlobalNamespace::TubeBloomPrePassLightReflectionEffect_TubeBloomPrePassLightWithHitPoint;
        }
        methods {
            inst fn Awake();
            inst fn LateUpdate();
            ctor fn New();
            inst fn RaycastAndSetLightLength(bounce: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLightReflectionEffect_TubeBloomPrePassLightWithHitPoint>, rayWorldOrigin: crate::UnityEngine::Vector3, rayDirection: crate::UnityEngine::Vector3, hitWorldPosition: __il::ByRefMut<crate::UnityEngine::Vector3>, hitReflection: __il::ByRefMut<crate::UnityEngine::Vector3>, length: __il::ByRefMut<f32>, endAlpha: __il::ByRefMut<f32>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_TubeBloomPrePassLightReflectionEffect+TubeBloomPrePassLightWithHitPoint"
)]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLightReflectionEffect/TubeBloomPrePassLightWithHitPoint", feature = "TubeBloomPrePassLightReflectionEffect+TubeBloomPrePassLightWithHitPoint")]
    class TubeBloomPrePassLightReflectionEffect_TubeBloomPrePassLightWithHitPoint: __il::Il2CppObject {
        fields {
            pub light: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>,
            pub showHitPoint: bool,
            pub hitPointGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub hitPointTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub hitPointLightWithId: __il::Gc<crate::GlobalNamespace::InstancedMaterialLightWithId>,
            pub hitPointDistanceToAlphaCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _hitPointState: bool,
        }
        methods {
            ctor fn New();
            inst fn SetActive(enabled: bool, mainLightColor: crate::UnityEngine::Color);
            inst fn SetCollisionLength(rayHitGeometry: bool, hit: crate::UnityEngine::RaycastHit);
            inst fn SetData(remainingLength: f32, startAlpha: f32, hitWorldPosition: crate::UnityEngine::Vector3, hitReflection: crate::UnityEngine::Vector3);
            inst fn _ctor() = ".ctor";
        }
    }
}
