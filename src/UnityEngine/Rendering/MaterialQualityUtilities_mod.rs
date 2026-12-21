use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+MaterialQualityUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "MaterialQualityUtilities", feature = "UnityEngine+Rendering+MaterialQualityUtilities")]
    class MaterialQualityUtilities: __il::Il2CppObject {
        methods {
            static fn FromIndex(index: i32) -> crate::UnityEngine::Rendering::MaterialQuality;
            static fn GetClosestQuality(availableLevels: crate::UnityEngine::Rendering::MaterialQuality, requestedLevel: crate::UnityEngine::Rendering::MaterialQuality) -> crate::UnityEngine::Rendering::MaterialQuality;
            static fn GetHighestQuality(levels: crate::UnityEngine::Rendering::MaterialQuality) -> crate::UnityEngine::Rendering::MaterialQuality;
            static fn SetGlobalShaderKeywords_CommandBuffer1(level: crate::UnityEngine::Rendering::MaterialQuality, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = "SetGlobalShaderKeywords";
            static fn SetGlobalShaderKeywords_MaterialQuality0(level: crate::UnityEngine::Rendering::MaterialQuality) = "SetGlobalShaderKeywords";
            static fn ToFirstIndex(level: crate::UnityEngine::Rendering::MaterialQuality) -> i32;
        }
    }
}
