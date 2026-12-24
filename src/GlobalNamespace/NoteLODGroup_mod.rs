use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteLODGroup")]
cordl_type! {
    #[il2cpp("", "NoteLODGroup", feature = "NoteLODGroup")]
    class NoteLODGroup: crate::GlobalNamespace::CustomLODGroup, marker = UnityObject {
        fields {
            pub _postProcessEnabled: __il::Gc<crate::GlobalNamespace::BoolSO>,
        }
        methods {
            virtual(4) fn GetStartupLevel() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_meshFilter() -> __il::Gc<crate::UnityEngine::MeshFilter>;
            inst fn get_meshRenderer() -> __il::Gc<crate::UnityEngine::MeshRenderer>;
        }
    }
}
