use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AlwaysVisibleQuad")]
cordl_type! {
    #[il2cpp("", "AlwaysVisibleQuad", feature = "AlwaysVisibleQuad")]
    class AlwaysVisibleQuad: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
