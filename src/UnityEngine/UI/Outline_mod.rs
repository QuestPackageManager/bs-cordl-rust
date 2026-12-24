use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Outline")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Outline", feature = "UnityEngine+UI+Outline")]
    class Outline: crate::UnityEngine::UI::Shadow, marker = UnityObject {
        methods {
            virtual(20) fn ModifyMesh(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
