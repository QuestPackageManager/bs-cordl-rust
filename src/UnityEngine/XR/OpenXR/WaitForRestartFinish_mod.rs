use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+WaitForRestartFinish")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "WaitForRestartFinish", feature = "UnityEngine+XR+OpenXR+WaitForRestartFinish")]
    class WaitForRestartFinish: crate::UnityEngine::CustomYieldInstruction {
        fields {
            pub m_Timeout: f32,
        }
        methods {
            ctor fn New(timeout: f32);
            inst fn _ctor(timeout: f32) = ".ctor";
            virtual(7) fn get_keepWaiting() -> bool;
        }
    }
}
