use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+XRBuiltinShaderConstants")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "XRBuiltinShaderConstants", feature = "UnityEngine+Experimental+Rendering+XRBuiltinShaderConstants")]
    class XRBuiltinShaderConstants: __il::Il2CppObject {
        methods {
            static fn SetBuiltinShaderConstants_CommandBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>) = "SetBuiltinShaderConstants";
            static fn SetBuiltinShaderConstants_RasterCommandBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>) = "SetBuiltinShaderConstants";
            static fn Update(xrPass: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, renderIntoTexture: bool);
            static fn UpdateBuiltinShaderConstants(viewMatrix: crate::UnityEngine::Matrix4x4, projMatrix: crate::UnityEngine::Matrix4x4, renderIntoTexture: bool, viewIndex: i32);
        }
    }
}
