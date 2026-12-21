use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcherDesc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCullingBatcherDesc", feature = "UnityEngine+Rendering+InstanceCullingBatcherDesc")]
    struct InstanceCullingBatcherDesc {
        fields {
            pub onCompleteCallback: __il::Gc<crate::UnityEngine::Rendering::OnCullingCompleteCallback>,
        }
        methods {
            static fn NewDefault() -> crate::UnityEngine::Rendering::InstanceCullingBatcherDesc;
        }
    }
}
