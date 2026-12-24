use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ISTPEnabledRenderPipeline")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ISTPEnabledRenderPipeline", feature = "UnityEngine+Rendering+ISTPEnabledRenderPipeline")]
    interface ISTPEnabledRenderPipeline, contract = ISTPEnabledRenderPipeline_Methods {
        methods {
            virtual(0) fn get_isStpUsed() -> bool;
        }
    }
}
