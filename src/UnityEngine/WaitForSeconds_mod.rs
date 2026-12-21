use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WaitForSeconds")]
cordl_type! {
    #[il2cpp("UnityEngine", "WaitForSeconds", feature = "UnityEngine+WaitForSeconds")]
    class WaitForSeconds: crate::UnityEngine::YieldInstruction {
        fields {
            pub m_Seconds: f32,
        }
        methods {
            ctor fn New(seconds: f32);
            inst fn _ctor(seconds: f32) = ".ctor";
        }
    }
}
