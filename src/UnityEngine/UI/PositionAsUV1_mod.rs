use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+PositionAsUV1")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "PositionAsUV1", feature = "UnityEngine+UI+PositionAsUV1")]
    class PositionAsUV1: crate::UnityEngine::UI::BaseMeshEffect, marker = UnityObject {
        methods {
            virtual(20) fn ModifyMesh(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
