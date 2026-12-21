use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchRendererGroupCreateInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchRendererGroupCreateInfo", feature = "UnityEngine+Rendering+BatchRendererGroupCreateInfo")]
    struct BatchRendererGroupCreateInfo {
        fields {
            pub cullingCallback: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup_OnPerformCulling>,
            pub finishedCullingCallback: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup_OnFinishedCulling>,
            pub userContext: crate::System::IntPtr,
        }
    }
}
