use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+API+UnityXRDisplay")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.API", "UnityXRDisplay", feature = "UnityEngine+XR+OpenXR+API+UnityXRDisplay")]
    class UnityXRDisplay: __il::Il2CppObject {
        consts {
            kUnityXRRenderTextureIdDontCare: u32 = 0u32;
            k_UnityOpenXRLib: &'static str = "UnityOpenXR";
        }
        methods {
            static fn CreateTexture(desc: crate::UnityEngine::XR::OpenXR::API::UnityXRRenderTextureDesc, id: __il::ByRefMut<u32>) -> bool;
            static fn DestroyTexture(textureId: u32) -> bool;
        }
    }
}
