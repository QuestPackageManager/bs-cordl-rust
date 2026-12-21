use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MirrorFrameData")]
cordl_type! {
    #[il2cpp("", "MirrorFrameData", feature = "MirrorFrameData")]
    class MirrorFrameData: crate::UnityEngine::Rendering::ContextItem {
        fields {
            pub reflectedViewLeft: crate::UnityEngine::Matrix4x4,
            pub reflectedProjLeft: crate::UnityEngine::Matrix4x4,
            pub reflectedViewRight: crate::UnityEngine::Matrix4x4,
            pub reflectedProjRight: crate::UnityEngine::Matrix4x4,
            pub cameraViewLeft: crate::UnityEngine::Matrix4x4,
            pub cameraProjLeft: crate::UnityEngine::Matrix4x4,
            pub cameraViewRight: crate::UnityEngine::Matrix4x4,
            pub cameraProjRight: crate::UnityEngine::Matrix4x4,
            pub singlePassStereo: bool,
            pub renderAllowed: bool,
        }
        methods {
            inst fn CleanupPass_CommandBuffer1(xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = "CleanupPass";
            inst fn CleanupPass_RasterCommandBuffer0(xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>) = "CleanupPass";
            ctor fn New();
            virtual(4) fn Reset();
            inst fn SetupPass_CommandBuffer1(xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = "SetupPass";
            inst fn SetupPass_RasterCommandBuffer0(xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>) = "SetupPass";
            inst fn _ctor() = ".ctor";
        }
    }
}
