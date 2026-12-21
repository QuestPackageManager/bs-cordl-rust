use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FSRUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FSRUtils", feature = "UnityEngine+Rendering+FSRUtils")]
    class FSRUtils: __il::Il2CppObject {
        consts {
            kDefaultSharpnessLinear: f32 = 0.92f32;
            kDefaultSharpnessStops: f32 = 0.2f32;
            kMaxSharpnessStops: f32 = 2.5f32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+FSRUtils+ShaderConstants")]
            pub ShaderConstants = crate::UnityEngine::Rendering::FSRUtils_ShaderConstants;
        }
        methods {
            static fn IsSupported() -> bool;
            static fn SetEasuConstants_BaseCommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, inputViewportSizeInPixels: crate::UnityEngine::Vector2, inputImageSizeInPixels: crate::UnityEngine::Vector2, outputImageSizeInPixels: crate::UnityEngine::Vector2) = "SetEasuConstants";
            static fn SetEasuConstants_CommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, inputViewportSizeInPixels: crate::UnityEngine::Vector2, inputImageSizeInPixels: crate::UnityEngine::Vector2, outputImageSizeInPixels: crate::UnityEngine::Vector2) = "SetEasuConstants";
            static fn SetRcasConstantsLinear_CommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, sharpnessLinear: f32) = "SetRcasConstantsLinear";
            static fn SetRcasConstantsLinear_RasterCommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, sharpnessLinear: f32) = "SetRcasConstantsLinear";
            static fn SetRcasConstants_BaseCommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, sharpnessStops: f32) = "SetRcasConstants";
            static fn SetRcasConstants_CommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, sharpnessStops: f32) = "SetRcasConstants";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FSRUtils+ShaderConstants")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FSRUtils/ShaderConstants", feature = "UnityEngine+Rendering+FSRUtils+ShaderConstants")]
    class FSRUtils_ShaderConstants: __il::Il2CppObject {}
}
