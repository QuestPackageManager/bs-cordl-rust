use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteDebrisSimplePhysics")]
cordl_type! {
    #[il2cpp("", "NoteDebrisSimplePhysics", feature = "NoteDebrisSimplePhysics")]
    class NoteDebrisSimplePhysics: crate::GlobalNamespace::NoteDebrisPhysics, marker = UnityObject {
        fields {
            pub _currentLinearVelocity: crate::UnityEngine::Vector3,
            pub _currentAngularVelocityDegrees: crate::UnityEngine::Vector3,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _gravity: crate::UnityEngine::Vector3,
            pub _firstUpdate: bool,
            pub _position: crate::UnityEngine::Vector3,
            pub _rotation: crate::UnityEngine::Quaternion,
        }
        methods {
            inst fn Awake();
            virtual(4) fn Init(linearVelocity: crate::UnityEngine::Vector3, angularVelocity: crate::UnityEngine::Vector3, forceOnlySimplePhysics: bool);
            inst fn LateUpdate();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_currentAngularVelocityDegrees() -> crate::UnityEngine::Vector3;
            inst fn get_currentLinearVelocity() -> crate::UnityEngine::Vector3;
        }
    }
}
