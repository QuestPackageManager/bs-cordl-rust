use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+RenderTextureDescriptor")]
cordl_type! {
    #[il2cpp("UnityEngine", "RenderTextureDescriptor", feature = "UnityEngine+RenderTextureDescriptor")]
    struct RenderTextureDescriptor {
        fields {
            pub _width_k__BackingField: i32,
            pub _height_k__BackingField: i32,
            pub _msaaSamples_k__BackingField: i32,
            pub _volumeDepth_k__BackingField: i32,
            pub _mipCount_k__BackingField: i32,
            pub _graphicsFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub _stencilFormat_k__BackingField: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub _depthStencilFormat_k__BackingField: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub _dimension_k__BackingField: crate::UnityEngine::Rendering::TextureDimension,
            pub _shadowSamplingMode_k__BackingField: crate::UnityEngine::Rendering::ShadowSamplingMode,
            pub _vrUsage_k__BackingField: crate::UnityEngine::VRTextureUsage,
            pub _flags: crate::UnityEngine::RenderTextureCreationFlags,
            pub _memoryless_k__BackingField: crate::UnityEngine::RenderTextureMemoryless,
        }
        methods {
            inst fn SetOrClearRenderTextureCreationFlag(value: bool, flag: crate::UnityEngine::RenderTextureCreationFlags);
            inst fn _ctor_GraphicsFormat_GraphicsFormat7(width: i32, height: i32, colorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, depthStencilFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) = ".ctor";
            inst fn _ctor_GraphicsFormat_GraphicsFormat_i32_8(width: i32, height: i32, colorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, depthStencilFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, mipCount: i32) = ".ctor";
            inst fn _ctor_GraphicsFormat_i32_3(width: i32, height: i32, colorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, depthBufferBits: i32) = ".ctor";
            inst fn _ctor_GraphicsFormat_i32_i32_6(width: i32, height: i32, colorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat, depthBufferBits: i32, mipCount: i32) = ".ctor";
            inst fn _ctor_RenderTextureFormat1(width: i32, height: i32, colorFormat: crate::UnityEngine::RenderTextureFormat) = ".ctor";
            inst fn _ctor_RenderTextureFormat_i32_2(width: i32, height: i32, colorFormat: crate::UnityEngine::RenderTextureFormat, depthBufferBits: i32) = ".ctor";
            inst fn _ctor_RenderTextureFormat_i32_i32_4(width: i32, height: i32, colorFormat: crate::UnityEngine::RenderTextureFormat, depthBufferBits: i32, mipCount: i32) = ".ctor";
            inst fn _ctor_RenderTextureFormat_i32_i32_RenderTextureReadWrite5(width: i32, height: i32, colorFormat: crate::UnityEngine::RenderTextureFormat, depthBufferBits: i32, mipCount: i32, readWrite: crate::UnityEngine::RenderTextureReadWrite) = ".ctor";
            inst fn _ctor_i32_i32_0(width: i32, height: i32) = ".ctor";
            inst fn get_autoGenerateMips() -> bool;
            inst fn get_bindMS() -> bool;
            inst fn get_colorFormat() -> crate::UnityEngine::RenderTextureFormat;
            inst fn get_depthBufferBits() -> i32;
            inst fn get_depthStencilFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn get_dimension() -> crate::UnityEngine::Rendering::TextureDimension;
            inst fn get_enableRandomWrite() -> bool;
            inst fn get_enableShadingRate() -> bool;
            inst fn get_graphicsFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn get_height() -> i32;
            inst fn get_memoryless() -> crate::UnityEngine::RenderTextureMemoryless;
            inst fn get_mipCount() -> i32;
            inst fn get_msaaSamples() -> i32;
            inst fn get_sRGB() -> bool;
            inst fn get_shadowSamplingMode() -> crate::UnityEngine::Rendering::ShadowSamplingMode;
            inst fn get_useDynamicScale() -> bool;
            inst fn get_useDynamicScaleExplicit() -> bool;
            inst fn get_useMipMap() -> bool;
            inst fn get_volumeDepth() -> i32;
            inst fn get_vrUsage() -> crate::UnityEngine::VRTextureUsage;
            inst fn get_width() -> i32;
            inst fn set_autoGenerateMips(value: bool);
            inst fn set_bindMS(value: bool);
            inst fn set_colorFormat(value: crate::UnityEngine::RenderTextureFormat);
            inst fn set_createdFromScript(value: bool);
            inst fn set_depthBufferBits(value: i32);
            inst fn set_depthStencilFormat(value: crate::UnityEngine::Experimental::Rendering::GraphicsFormat);
            inst fn set_dimension(value: crate::UnityEngine::Rendering::TextureDimension);
            inst fn set_enableRandomWrite(value: bool);
            inst fn set_enableShadingRate(value: bool);
            inst fn set_graphicsFormat(value: crate::UnityEngine::Experimental::Rendering::GraphicsFormat);
            inst fn set_height(value: i32);
            inst fn set_memoryless(value: crate::UnityEngine::RenderTextureMemoryless);
            inst fn set_mipCount(value: i32);
            inst fn set_msaaSamples(value: i32);
            inst fn set_sRGB(value: bool);
            inst fn set_shadowSamplingMode(value: crate::UnityEngine::Rendering::ShadowSamplingMode);
            inst fn set_stencilFormat(value: crate::UnityEngine::Experimental::Rendering::GraphicsFormat);
            inst fn set_useDynamicScale(value: bool);
            inst fn set_useDynamicScaleExplicit(value: bool);
            inst fn set_useMipMap(value: bool);
            inst fn set_volumeDepth(value: i32);
            inst fn set_vrUsage(value: crate::UnityEngine::VRTextureUsage);
            inst fn set_width(value: i32);
        }
    }
}
