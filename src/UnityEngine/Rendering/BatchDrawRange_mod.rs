use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchDrawRange")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchDrawRange", feature = "UnityEngine+Rendering+BatchDrawRange")]
    struct BatchDrawRange {
        fields {
            pub drawCommandsType: crate::UnityEngine::Rendering::BatchDrawCommandType,
            pub drawCommandsBegin: u32,
            pub drawCommandsCount: u32,
            pub filterSettings: crate::UnityEngine::Rendering::BatchFilterSettings,
        }
    }
}
