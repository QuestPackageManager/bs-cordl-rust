use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteBigCuttableColliderSize")]
cordl_type! {
    #[il2cpp("", "NoteBigCuttableColliderSize", feature = "NoteBigCuttableColliderSize")]
    class NoteBigCuttableColliderSize: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::INoteControllerDidInitEvent,
        }
        fields {
            pub _noteController: __il::Gc<crate::GlobalNamespace::NoteController>,
            pub _boxCollider: __il::Gc<crate::UnityEngine::BoxCollider>,
            pub _defaultColliderSize: crate::UnityEngine::Vector3,
        }
        methods {
            inst fn Awake();
            inst fn HandleNoteControllerDidInit(noteController: __il::Gc<crate::GlobalNamespace::NoteControllerBase>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
