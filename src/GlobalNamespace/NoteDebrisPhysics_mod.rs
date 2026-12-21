use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteDebrisPhysics")]
cordl_type! {
    #[il2cpp("", "NoteDebrisPhysics", feature = "NoteDebrisPhysics")]
    class NoteDebrisPhysics: crate::UnityEngine::MonoBehaviour {
        methods {
            virtual(4) fn Init(linearVelocity: crate::UnityEngine::Vector3, angularVelocity: crate::UnityEngine::Vector3, forceOnlySimplePhysics: bool);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
