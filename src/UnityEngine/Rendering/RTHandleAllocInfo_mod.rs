use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RTHandleAllocInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RTHandleAllocInfo", feature = "UnityEngine+Rendering+RTHandleAllocInfo")]
    struct RTHandleAllocInfo {
        fields {
            pub _slices_k__BackingField: i32,
            pub _format_k__BackingField: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
            pub _filterMode_k__BackingField: crate::UnityEngine::FilterMode,
            pub _wrapModeU_k__BackingField: crate::UnityEngine::TextureWrapMode,
            pub _wrapModeV_k__BackingField: crate::UnityEngine::TextureWrapMode,
            pub _wrapModeW_k__BackingField: crate::UnityEngine::TextureWrapMode,
            pub _dimension_k__BackingField: crate::UnityEngine::Rendering::TextureDimension,
            pub _enableRandomWrite_k__BackingField: bool,
            pub _useMipMap_k__BackingField: bool,
            pub _autoGenerateMips_k__BackingField: bool,
            pub _isShadowMap_k__BackingField: bool,
            pub _anisoLevel_k__BackingField: i32,
            pub _mipMapBias_k__BackingField: f32,
            pub _msaaSamples_k__BackingField: crate::UnityEngine::Rendering::MSAASamples,
            pub _bindTextureMS_k__BackingField: bool,
            pub _useDynamicScale_k__BackingField: bool,
            pub _useDynamicScaleExplicit_k__BackingField: bool,
            pub _memoryless_k__BackingField: crate::UnityEngine::RenderTextureMemoryless,
            pub _vrUsage_k__BackingField: crate::UnityEngine::VRTextureUsage,
            pub _enableShadingRate_k__BackingField: bool,
            pub _name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_anisoLevel() -> i32;
            inst fn get_autoGenerateMips() -> bool;
            inst fn get_bindTextureMS() -> bool;
            inst fn get_dimension() -> crate::UnityEngine::Rendering::TextureDimension;
            inst fn get_enableRandomWrite() -> bool;
            inst fn get_enableShadingRate() -> bool;
            inst fn get_filterMode() -> crate::UnityEngine::FilterMode;
            inst fn get_format() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            inst fn get_isShadowMap() -> bool;
            inst fn get_memoryless() -> crate::UnityEngine::RenderTextureMemoryless;
            inst fn get_mipMapBias() -> f32;
            inst fn get_msaaSamples() -> crate::UnityEngine::Rendering::MSAASamples;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_slices() -> i32;
            inst fn get_useDynamicScale() -> bool;
            inst fn get_useDynamicScaleExplicit() -> bool;
            inst fn get_useMipMap() -> bool;
            inst fn get_vrUsage() -> crate::UnityEngine::VRTextureUsage;
            inst fn get_wrapModeU() -> crate::UnityEngine::TextureWrapMode;
            inst fn get_wrapModeV() -> crate::UnityEngine::TextureWrapMode;
            inst fn get_wrapModeW() -> crate::UnityEngine::TextureWrapMode;
            inst fn set_anisoLevel(value: i32);
            inst fn set_autoGenerateMips(value: bool);
            inst fn set_bindTextureMS(value: bool);
            inst fn set_dimension(value: crate::UnityEngine::Rendering::TextureDimension);
            inst fn set_enableRandomWrite(value: bool);
            inst fn set_enableShadingRate(value: bool);
            inst fn set_filterMode(value: crate::UnityEngine::FilterMode);
            inst fn set_format(value: crate::UnityEngine::Experimental::Rendering::GraphicsFormat);
            inst fn set_isShadowMap(value: bool);
            inst fn set_memoryless(value: crate::UnityEngine::RenderTextureMemoryless);
            inst fn set_mipMapBias(value: f32);
            inst fn set_msaaSamples(value: crate::UnityEngine::Rendering::MSAASamples);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_slices(value: i32);
            inst fn set_useDynamicScale(value: bool);
            inst fn set_useDynamicScaleExplicit(value: bool);
            inst fn set_useMipMap(value: bool);
            inst fn set_vrUsage(value: crate::UnityEngine::VRTextureUsage);
            inst fn set_wrapModeU(value: crate::UnityEngine::TextureWrapMode);
            inst fn set_wrapModeV(value: crate::UnityEngine::TextureWrapMode);
            inst fn set_wrapModeW(value: crate::UnityEngine::TextureWrapMode);
        }
    }
}
