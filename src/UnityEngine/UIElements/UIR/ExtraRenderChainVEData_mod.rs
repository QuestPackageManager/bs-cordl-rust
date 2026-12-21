use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+ExtraRenderChainVEData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "ExtraRenderChainVEData", feature = "UnityEngine+UIElements+UIR+ExtraRenderChainVEData")]
    class ExtraRenderChainVEData: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::UIR::ExtraRenderChainVEData>> {
        fields {
            pub extraMesh: __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNode_1<__il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>>>,
        }
        methods {
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
        }
    }
}
