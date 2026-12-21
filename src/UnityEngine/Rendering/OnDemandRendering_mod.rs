use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OnDemandRendering")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OnDemandRendering", feature = "UnityEngine+Rendering+OnDemandRendering")]
    class OnDemandRendering: __il::Il2CppObject {
        methods {
            static fn GetRenderFrameInterval(frameInterval: __il::ByRefMut<i32>);
            static fn get_renderFrameInterval() -> i32;
        }
    }
}
