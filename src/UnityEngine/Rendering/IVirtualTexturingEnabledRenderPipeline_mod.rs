use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IVirtualTexturingEnabledRenderPipeline")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IVirtualTexturingEnabledRenderPipeline", feature = "UnityEngine+Rendering+IVirtualTexturingEnabledRenderPipeline")]
    interface IVirtualTexturingEnabledRenderPipeline, contract = IVirtualTexturingEnabledRenderPipeline_Methods {
        methods {
            virtual(0) fn get_virtualTexturingEnabled() -> bool;
        }
    }
}
