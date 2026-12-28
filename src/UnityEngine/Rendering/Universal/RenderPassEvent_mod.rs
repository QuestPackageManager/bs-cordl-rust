use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderPassEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderPassEvent")]
    enum RenderPassEvent: i32 {
        BeforeRendering = 0i32,
        BeforeRenderingShadows = 50i32,
        AfterRenderingShadows = 100i32,
        BeforeRenderingPrePasses = 150i32,
        AfterRenderingPrePasses = 200i32,
        BeforeRenderingGbuffer = 210i32,
        AfterRenderingGbuffer = 220i32,
        BeforeRenderingDeferredLights = 230i32,
        AfterRenderingDeferredLights = 240i32,
        BeforeRenderingOpaques = 250i32,
        AfterRenderingOpaques = 300i32,
        BeforeRenderingSkybox = 350i32,
        AfterRenderingSkybox = 400i32,
        BeforeRenderingTransparents = 450i32,
        AfterRenderingTransparents = 500i32,
        BeforeRenderingPostProcessing = 550i32,
        AfterRenderingPostProcessing = 600i32,
        AfterRendering = 1000i32,
    }
}
