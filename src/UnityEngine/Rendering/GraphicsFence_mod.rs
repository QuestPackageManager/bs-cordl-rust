use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GraphicsFence")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GraphicsFence", feature = "UnityEngine+Rendering+GraphicsFence")]
    struct GraphicsFence {
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_Version: i32,
            pub m_FenceType: crate::UnityEngine::Rendering::GraphicsFenceType,
        }
        methods {
            inst fn GetPlatformNotSupportedVersion() -> i32;
            static fn GetVersionNumber(fencePtr: crate::System::IntPtr) -> i32;
            inst fn InitPostAllocation();
            inst fn IsFencePending() -> bool;
            static fn TranslateSynchronizationStageToFlags(s: crate::UnityEngine::Rendering::SynchronisationStage) -> crate::UnityEngine::Rendering::SynchronisationStageFlags;
            inst fn Validate();
        }
    }
}
