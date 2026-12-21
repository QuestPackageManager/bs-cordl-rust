use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+TopLevelAccelStruct")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "TopLevelAccelStruct", feature = "UnityEngine+Rendering+RadeonRays+TopLevelAccelStruct")]
    struct TopLevelAccelStruct {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub topLevelBvh: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub bottomLevelBvhs: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub instanceInfos: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
            pub instanceCount: u32,
        }
        methods {
            inst fn Dispose();
        }
    }
}
