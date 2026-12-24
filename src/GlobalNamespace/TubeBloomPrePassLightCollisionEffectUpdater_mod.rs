use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater")]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLightCollisionEffectUpdater", feature = "TubeBloomPrePassLightCollisionEffectUpdater")]
    class TubeBloomPrePassLightCollisionEffectUpdater: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _numEffects: i32,
            pub _effects: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffect>>>,
            pub _finalJobHandle: crate::Unity::Jobs::JobHandle,
            pub _hitPointRoots: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Transform>>>,
            pub _effectTransforms: crate::UnityEngine::Jobs::TransformAccessArray,
            pub _scalingTransforms: crate::UnityEngine::Jobs::TransformAccessArray,
            pub _hitPointTransforms: crate::UnityEngine::Jobs::TransformAccessArray,
            pub _effectData: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData>,
            pub _raycastCommands: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::RaycastCommand>,
            pub _raycastResults: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::RaycastHit>,
        }
        consts {
            kInitialCapacity: i32 = 1024i32;
            kTransformsPerRoot: i32 = 64i32;
        }
        types {
            #[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
            pub EffectData = crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData;
            #[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
            pub ExtractScaleJob = crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob;
            #[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
            pub InitialiseRaycastsJob = crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob;
            #[cfg(feature = "TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
            pub UpdateHitPointsJob = crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob;
        }
        methods {
            inst fn Add(effect: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffect>);
            inst fn Awake();
            inst fn ExpandCapacity(_cordl_size: i32);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn Remove(effect: __il::Gc<crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffect>);
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLightCollisionEffectUpdater/EffectData", feature = "TubeBloomPrePassLightCollisionEffectUpdater+EffectData")]
    struct TubeBloomPrePassLightCollisionEffectUpdater_EffectData {
        fields {
            pub environmentLayerMask: i32,
            pub showHit: bool,
            pub useScale: bool,
            pub hit: bool,
            pub length: f32,
            pub scale: crate::Unity::Mathematics::float3,
        }
    }
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLightCollisionEffectUpdater/ExtractScaleJob", feature = "TubeBloomPrePassLightCollisionEffectUpdater+ExtractScaleJob")]
    struct TubeBloomPrePassLightCollisionEffectUpdater_ExtractScaleJob {
        implements {
            crate::UnityEngine::Jobs::IJobParallelForTransform,
        }
        fields {
            pub effectData: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData>,
        }
        methods {
            inst fn Execute(index: i32, transform: crate::UnityEngine::Jobs::TransformAccess);
        }
    }
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLightCollisionEffectUpdater/InitialiseRaycastsJob", feature = "TubeBloomPrePassLightCollisionEffectUpdater+InitialiseRaycastsJob")]
    struct TubeBloomPrePassLightCollisionEffectUpdater_InitialiseRaycastsJob {
        implements {
            crate::UnityEngine::Jobs::IJobParallelForTransform,
        }
        fields {
            pub effectData: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData>,
            pub raycastCommands: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::RaycastCommand>,
        }
        methods {
            inst fn Execute(index: i32, transform: crate::UnityEngine::Jobs::TransformAccess);
        }
    }
}
#[cfg(feature = "cordl_class_TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
cordl_type! {
    #[il2cpp("", "TubeBloomPrePassLightCollisionEffectUpdater/UpdateHitPointsJob", feature = "TubeBloomPrePassLightCollisionEffectUpdater+UpdateHitPointsJob")]
    struct TubeBloomPrePassLightCollisionEffectUpdater_UpdateHitPointsJob {
        implements {
            crate::UnityEngine::Jobs::IJobParallelForTransform,
        }
        fields {
            pub effectData: crate::Unity::Collections::NativeArray_1<crate::GlobalNamespace::TubeBloomPrePassLightCollisionEffectUpdater_EffectData>,
            pub raycastHits: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::RaycastHit>,
        }
        methods {
            inst fn Execute(index: i32, transform: crate::UnityEngine::Jobs::TransformAccess);
        }
    }
}
