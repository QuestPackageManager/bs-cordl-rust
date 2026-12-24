use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteDebris")]
cordl_type! {
    #[il2cpp("", "NoteDebris", feature = "NoteDebris")]
    class NoteDebris: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _meshTransform: __il::Gc<crate::UnityEngine::Transform>,
            pub _physics: __il::Gc<crate::GlobalNamespace::NoteDebrisPhysics>,
            pub _materialPropertyBlockController: __il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>,
            pub _cutoutCurve: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _maxCutPointCenterDistance: f32,
            pub _centroidComputationMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>,
            pub _elapsedTime: f32,
            pub _lifeTime: f32,
            pub _didFinishEvent: __il::Gc<crate::GlobalNamespace::LazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteDebrisDidFinishEvent>>>,
        }
        types {
            #[cfg(feature = "NoteDebris+Pool")]
            pub Pool = crate::GlobalNamespace::NoteDebris_Pool;
        }
        methods {
            inst fn Awake();
            inst fn Init(colorType: crate::GlobalNamespace::ColorType, notePos: crate::UnityEngine::Vector3, noteRot: crate::UnityEngine::Quaternion, noteMoveVec: crate::UnityEngine::Vector3, noteScale: crate::UnityEngine::Vector3, positionOffset: crate::UnityEngine::Vector3, rotationOffset: crate::UnityEngine::Quaternion, cutPoint: crate::UnityEngine::Vector3, cutNormal: crate::UnityEngine::Vector3, force: crate::UnityEngine::Vector3, torque: crate::UnityEngine::Vector3, lifeTime: f32, cutoutOffset: crate::UnityEngine::Vector3, forceOnlySimplePhysics: bool);
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn get_didFinishEvent() -> __il::Gc<crate::GlobalNamespace::ILazyCopyHashSet_1<__il::Gc<crate::GlobalNamespace::INoteDebrisDidFinishEvent>>>;
        }
    }
}
#[cfg(feature = "cordl_class_NoteDebris+Pool")]
cordl_type! {
    #[il2cpp("", "NoteDebris/Pool", feature = "NoteDebris+Pool")]
    class NoteDebris_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::NoteDebris>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
