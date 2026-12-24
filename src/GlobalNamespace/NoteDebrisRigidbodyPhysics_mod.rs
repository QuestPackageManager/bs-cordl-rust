use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteDebrisRigidbodyPhysics")]
cordl_type! {
    #[il2cpp("", "NoteDebrisRigidbodyPhysics", feature = "NoteDebrisRigidbodyPhysics")]
    class NoteDebrisRigidbodyPhysics: crate::GlobalNamespace::NoteDebrisPhysics, marker = UnityObject {
        fields {
            pub _rigidbody: __il::Gc<crate::UnityEngine::Rigidbody>,
            pub _simplePhysics: __il::Gc<crate::GlobalNamespace::NoteDebrisSimplePhysics>,
            pub _firstUpdate: bool,
        }
        methods {
            inst fn Awake();
            inst fn FixedUpdate();
            virtual(4) fn Init(linearVelocity: crate::UnityEngine::Vector3, angularVelocity: crate::UnityEngine::Vector3, forceOnlySimplePhysics: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
