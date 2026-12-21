use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ExtraRenderData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "ExtraRenderData", feature = "UnityEngine+UIElements+UIR+ExtraRenderData")]
    class ExtraRenderData: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::UIR::ExtraRenderData>> {
        fields {
            pub extraMesh: __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNode_1<__il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
