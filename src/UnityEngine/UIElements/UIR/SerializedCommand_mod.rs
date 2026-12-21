use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+SerializedCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "SerializedCommand", feature = "UnityEngine+UIElements+UIR+SerializedCommand")]
    struct SerializedCommand {
        fields {
            pub _cordl_type: crate::UnityEngine::UIElements::UIR::SerializedCommandType,
            pub vertexBuffer: crate::System::IntPtr,
            pub indexBuffer: crate::System::IntPtr,
            pub firstRange: i32,
            pub rangeCount: i32,
            pub textureName: i32,
            pub texturePtr: crate::System::IntPtr,
            pub gpuDataOffset: i32,
            pub gpuData0: crate::UnityEngine::Vector4,
            pub gpuData1: crate::UnityEngine::Vector4,
            pub userProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
        }
    }
}
