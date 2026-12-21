use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+Rendering+GraphicsFormatUtility")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.Rendering", "GraphicsFormatUtility", feature = "UnityEngine+Experimental+Rendering+GraphicsFormatUtility")]
    class GraphicsFormatUtility: __il::Il2CppObject {
        methods {
            static fn CanDecompressFormat_GraphicsFormat1(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool = "CanDecompressFormat";
            static fn CanDecompressFormat__cordl_bool0(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, wholeImage: bool) -> bool = "CanDecompressFormat";
            static fn GetAlphaComponentCount(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> u32;
            static fn GetBlockSize(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> u32;
            static fn GetComponentCount(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> u32;
            static fn GetDepthBits(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> i32;
            static fn GetDepthStencilFormatFromBitsLegacy_Native(minimumDepthBits: i32) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetDepthStencilFormat_i32_0(depthBits: i32) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat = "GetDepthStencilFormat";
            static fn GetDepthStencilFormat_i32_1(minimumDepthBits: i32, minimumStencilBits: i32) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat = "GetDepthStencilFormat";
            static fn GetFormat(texture: __il::Gc<crate::UnityEngine::Texture>) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetFormatString(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> __il::Gc<__il::Il2CppString>;
            static fn GetFormatString_Injected(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetFormat_Injected(texture: crate::System::IntPtr) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetGraphicsFormat_Native_RenderTextureFormat(format: crate::UnityEngine::RenderTextureFormat, isSRGB: bool) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetGraphicsFormat_Native_TextureFormat(format: crate::UnityEngine::TextureFormat, isSRGB: bool) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetGraphicsFormat_RenderTextureFormat_RenderTextureReadWrite2(format: crate::UnityEngine::RenderTextureFormat, readWrite: crate::UnityEngine::RenderTextureReadWrite) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat = "GetGraphicsFormat";
            static fn GetGraphicsFormat_RenderTextureFormat__cordl_bool1(format: crate::UnityEngine::RenderTextureFormat, isSRGB: bool) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat = "GetGraphicsFormat";
            static fn GetGraphicsFormat_TextureFormat__cordl_bool0(format: crate::UnityEngine::TextureFormat, isSRGB: bool) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat = "GetGraphicsFormat";
            static fn GetLinearFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetRenderTextureFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::RenderTextureFormat;
            static fn GetSRGBFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            static fn GetSwizzleA(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::Rendering::FormatSwizzle;
            static fn GetSwizzleB(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::Rendering::FormatSwizzle;
            static fn GetSwizzleG(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::Rendering::FormatSwizzle;
            static fn GetSwizzleR(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::Rendering::FormatSwizzle;
            static fn HasAlphaChannel(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            static fn IsAlphaOnlyFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            static fn IsCompressedFormat(format: crate::UnityEngine::TextureFormat) -> bool;
            static fn IsCompressedFormat_Native_TextureFormat(format: crate::UnityEngine::TextureFormat) -> bool;
            static fn IsCrunchFormat(format: crate::UnityEngine::TextureFormat) -> bool;
            static fn IsDepthFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            static fn IsDepthStencilFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            static fn IsFloatFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            static fn IsHalfFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            static fn IsPVRTCFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            static fn IsSRGBFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
            static fn IsStencilFormat(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> bool;
        }
    }
}
