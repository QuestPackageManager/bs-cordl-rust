use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Texture")]
cordl_type! {
    #[il2cpp("UnityEngine", "Texture", feature = "UnityEngine+Texture")]
    class Texture: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            inst fn CreateNativeArrayLengthOverflowException() -> __il::Gc<crate::UnityEngine::UnityException>;
            inst fn CreateNonReadableException(t: __il::Gc<crate::UnityEngine::Texture>) -> __il::Gc<crate::UnityEngine::UnityException>;
            inst fn GetDataHeight() -> i32;
            static fn GetDataHeight_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn GetDataWidth() -> i32;
            static fn GetDataWidth_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn GetDimension() -> crate::UnityEngine::Rendering::TextureDimension;
            static fn GetDimension_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::Rendering::TextureDimension;
            inst fn GetNativeTexturePtr() -> crate::System::IntPtr;
            static fn GetNativeTexturePtr_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetPixelDataOffset(mipLevel: i32, element: i32) -> u64;
            static fn GetPixelDataOffset_Injected(_unity_self: crate::System::IntPtr, mipLevel: i32, element: i32) -> u64;
            inst fn GetPixelDataSize(mipLevel: i32, element: i32) -> u64;
            static fn GetPixelDataSize_Injected(_unity_self: crate::System::IntPtr, mipLevel: i32, element: i32) -> u64;
            inst fn GetTextureColorSpace_GraphicsFormat1(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::TextureColorSpace = "GetTextureColorSpace";
            inst fn GetTextureColorSpace__cordl_bool0(linear: bool) -> crate::UnityEngine::TextureColorSpace = "GetTextureColorSpace";
            inst fn IgnoreMipmapLimitCannotBeToggledException(t: __il::Gc<crate::UnityEngine::Texture>) -> __il::Gc<crate::UnityEngine::UnityException>;
            inst fn IncrementUpdateCount();
            static fn IncrementUpdateCount_Injected(_unity_self: crate::System::IntPtr);
            inst fn Internal_GetActiveTextureColorSpace() -> i32;
            static fn Internal_GetActiveTextureColorSpace_Injected(_unity_self: crate::System::IntPtr) -> i32;
            ctor fn New();
            static fn SetStreamingTextureMaterialDebugProperties(materialTextureSlot: i32);
            static fn SetStreamingTextureMaterialDebugPropertiesWithSlot(materialTextureSlot: i32);
            inst fn ValidateFormat_GraphicsFormat_GraphicsFormatUsage1(format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, usage: crate::UnityEngine::Experimental::Rendering::GraphicsFormatUsage) -> bool = "ValidateFormat";
            inst fn ValidateFormat_TextureFormat0(format: crate::UnityEngine::TextureFormat) -> bool = "ValidateFormat";
            inst fn _ctor() = ".ctor";
            inst fn get_activeTextureColorSpace() -> crate::UnityEngine::ColorSpace;
            inst fn get_anisoLevel() -> i32;
            static fn get_anisoLevel_Injected(_unity_self: crate::System::IntPtr) -> i32;
            virtual(9) fn get_dimension() -> crate::UnityEngine::Rendering::TextureDimension;
            inst fn get_filterMode() -> crate::UnityEngine::FilterMode;
            static fn get_filterMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::FilterMode;
            virtual(4) fn get_graphicsFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            virtual(7) fn get_height() -> i32;
            virtual(11) fn get_isReadable() -> bool;
            static fn get_isReadable_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_mipMapBias() -> f32;
            static fn get_mipMapBias_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_mipmapCount() -> i32;
            static fn get_mipmapCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            static fn get_streamingTextureDiscardUnusedMips() -> bool;
            inst fn get_texelSize() -> crate::UnityEngine::Vector2;
            static fn get_texelSize_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_updateCount() -> u32;
            static fn get_updateCount_Injected(_unity_self: crate::System::IntPtr) -> u32;
            virtual(5) fn get_width() -> i32;
            inst fn get_wrapMode() -> crate::UnityEngine::TextureWrapMode;
            static fn get_wrapMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::TextureWrapMode;
            inst fn set_anisoLevel(value: i32);
            static fn set_anisoLevel_Injected(_unity_self: crate::System::IntPtr, value: i32);
            virtual(10) fn set_dimension(value: crate::UnityEngine::Rendering::TextureDimension);
            inst fn set_filterMode(value: crate::UnityEngine::FilterMode);
            static fn set_filterMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::FilterMode);
            virtual(8) fn set_height(value: i32);
            inst fn set_mipMapBias(value: f32);
            static fn set_mipMapBias_Injected(_unity_self: crate::System::IntPtr, value: f32);
            static fn set_streamingTextureDiscardUnusedMips(value: bool);
            virtual(6) fn set_width(value: i32);
            inst fn set_wrapMode(value: crate::UnityEngine::TextureWrapMode);
            inst fn set_wrapModeU(value: crate::UnityEngine::TextureWrapMode);
            static fn set_wrapModeU_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::TextureWrapMode);
            inst fn set_wrapModeV(value: crate::UnityEngine::TextureWrapMode);
            static fn set_wrapModeV_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::TextureWrapMode);
            inst fn set_wrapModeW(value: crate::UnityEngine::TextureWrapMode);
            static fn set_wrapModeW_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::TextureWrapMode);
            static fn set_wrapMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::TextureWrapMode);
        }
    }
}
