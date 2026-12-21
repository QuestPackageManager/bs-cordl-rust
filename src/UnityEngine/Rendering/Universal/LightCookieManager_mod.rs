use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightCookieManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightCookieManager", feature = "UnityEngine+Rendering+Universal+LightCookieManager")]
    class LightCookieManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_AdditionalLightsCookieAtlas: __il::Gc<crate::UnityEngine::Rendering::Texture2DAtlas>,
            pub m_AdditionalLightsCookieShaderData: __il::Gc<crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieShaderData>,
            pub m_Settings: crate::UnityEngine::Rendering::Universal::LightCookieManager_Settings,
            pub m_WorkMem: __il::Gc<crate::UnityEngine::Rendering::Universal::LightCookieManager_WorkMemory>,
            pub m_VisibleLightIndexToShaderDataIndex: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_CookieSizeDivisor: i32,
            pub m_PrevCookieRequestPixelCount: u32,
            pub m_PrevWarnFrame: i32,
            pub _IsKeywordLightCookieEnabled_k__BackingField: bool,
        }
        consts {
            k_MaxCookieSizeDivisor: i32 = 16i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+LightCookieManager+LightCookieMapping")]
            pub LightCookieMapping = crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieMapping;
            #[cfg(feature = "UnityEngine+Rendering+Universal+LightCookieManager+LightCookieShaderData")]
            pub LightCookieShaderData = crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieShaderData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+LightCookieManager+LightCookieShaderFormat")]
            pub LightCookieShaderFormat = crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieShaderFormat;
            #[cfg(feature = "UnityEngine+Rendering+Universal+LightCookieManager+Settings")]
            pub Settings = crate::UnityEngine::Rendering::Universal::LightCookieManager_Settings;
            #[cfg(feature = "UnityEngine+Rendering+Universal+LightCookieManager+ShaderProperty")]
            pub ShaderProperty = crate::UnityEngine::Rendering::Universal::LightCookieManager_ShaderProperty;
            #[cfg(feature = "UnityEngine+Rendering+Universal+LightCookieManager+WorkMemory")]
            pub WorkMemory = crate::UnityEngine::Rendering::Universal::LightCookieManager_WorkMemory;
            #[cfg(feature = "UnityEngine+Rendering+Universal+LightCookieManager+WorkSlice_1")]
            pub WorkSlice_1<T> = crate::UnityEngine::Rendering::Universal::LightCookieManager_WorkSlice_1<T>;
        }
        methods {
            inst fn AdjustUVRect(uvScaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>, cookie: __il::Gc<crate::UnityEngine::Texture>, cookieSize: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn ApproximateCookieSizeDivisor(requestAtlasRatio: f32) -> i32;
            inst fn ComputeCookieRequestPixelCount(validLightMappings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::LightCookieManager_WorkSlice_1<crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieMapping>>) -> u32;
            inst fn ComputeOctahedralCookieSize(cookie: __il::Gc<crate::UnityEngine::Texture>) -> i32;
            inst fn Dispose();
            inst fn Fetch2D(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cookie: __il::Gc<crate::UnityEngine::Texture>, cookieSizeDivisor: i32) -> crate::UnityEngine::Vector4;
            inst fn FetchCube(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cookie: __il::Gc<crate::UnityEngine::Texture>, cookieSizeDivisor: i32) -> crate::UnityEngine::Vector4;
            inst fn FetchUVRects(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, validLightMappings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::LightCookieManager_WorkSlice_1<crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieMapping>>, textureAtlasUVRects: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>, cookieSizeDivisor: i32) -> i32;
            inst fn FilterAndValidateAdditionalLights(lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, validLightMappings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieMapping>>) -> i32;
            inst fn GetLightCookieShaderDataIndex(visibleLightIndex: i32) -> i32;
            inst fn GetLightCookieShaderFormat(cookieFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat) -> crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieShaderFormat;
            inst fn GetLightUVScaleOffset(additionalLightData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalAdditionalLightData>>, uvTransform: __il::ByRefMut<crate::UnityEngine::Matrix4x4>);
            inst fn InitAdditionalLights(_cordl_size: i32);
            ctor fn New(settings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::LightCookieManager_Settings>);
            inst fn Setup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>);
            inst fn SetupAdditionalLights(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>) -> bool;
            inst fn SetupMainLight(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, visibleMainLight: __il::ByRefMut<crate::UnityEngine::Rendering::VisibleLight>) -> bool;
            inst fn ShrinkUVRect(uvScaleOffset: __il::ByRefMut<crate::UnityEngine::Vector4>, amountPixels: f32, cookieSize: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn UpdateAdditionalLightsAtlas(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, validLightMappings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::LightCookieManager_WorkSlice_1<crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieMapping>>, textureAtlasUVRects: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>) -> i32;
            inst fn UploadAdditionalLights(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, lightData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalLightData>, validLightMappings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::LightCookieManager_WorkSlice_1<crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieMapping>>, validUvRects: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::LightCookieManager_WorkSlice_1<crate::UnityEngine::Vector4>>);
            inst fn _ctor(settings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::LightCookieManager_Settings>) = ".ctor";
            inst fn get_AdditionalLightsCookieAtlasTexture() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            inst fn get_IsKeywordLightCookieEnabled() -> bool;
            inst fn isInitialized() -> bool;
            inst fn set_IsKeywordLightCookieEnabled(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+LightCookieManager+LightCookieMapping"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightCookieManager/LightCookieMapping", feature = "UnityEngine+Rendering+Universal+LightCookieManager+LightCookieMapping")]
    struct LightCookieManager_LightCookieMapping {
        fields {
            pub visibleLightIndex: u16,
            pub lightBufferIndex: u16,
            pub light: __il::Gc<crate::UnityEngine::Light>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+LightCookieManager+LightCookieShaderData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightCookieManager/LightCookieShaderData", feature = "UnityEngine+Rendering+Universal+LightCookieManager+LightCookieShaderData")]
    class LightCookieManager_LightCookieShaderData: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Size: i32,
            pub m_UseStructuredBuffer: bool,
            pub m_WorldToLightCpuData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_AtlasUVRectCpuData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_LightTypeCpuData: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_CookieEnableBitsCpuData: crate::UnityEngine::Rendering::Universal::ShaderBitArray,
            pub m_WorldToLightBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_AtlasUVRectBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_LightTypeBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub _isUploaded_k__BackingField: bool,
        }
        methods {
            inst fn Clear(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn Dispose();
            ctor fn New(_cordl_size: i32, useStructuredBuffer: bool);
            inst fn Resize(_cordl_size: i32);
            inst fn Upload(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn _ctor(_cordl_size: i32, useStructuredBuffer: bool) = ".ctor";
            inst fn get_atlasUVRects() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>;
            inst fn get_cookieEnableBits() -> crate::UnityEngine::Rendering::Universal::ShaderBitArray;
            inst fn get_isUploaded() -> bool;
            inst fn get_lightTypes() -> __il::Gc<__il::Il2CppArray<f32>>;
            inst fn get_worldToLights() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>;
            inst fn set_isUploaded(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+LightCookieManager+LightCookieShaderFormat"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightCookieManager/LightCookieShaderFormat")]
    enum LightCookieManager_LightCookieShaderFormat: i32 {
        Alpha = 1i32,
        None = -1i32,
        RGB = 0i32,
        Red = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightCookieManager+Settings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightCookieManager/Settings", feature = "UnityEngine+Rendering+Universal+LightCookieManager+Settings")]
    struct LightCookieManager_Settings {
        fields {
            pub atlas: crate::UnityEngine::Rendering::Universal::LightCookieManager_Settings_AtlasSettings,
            pub maxAdditionalLights: i32,
            pub cubeOctahedralSizeScale: f32,
            pub useStructuredBuffer: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+LightCookieManager+Settings+AtlasSettings")]
            pub AtlasSettings = crate::UnityEngine::Rendering::Universal::LightCookieManager_Settings_AtlasSettings;
        }
        methods {
            static fn Create() -> crate::UnityEngine::Rendering::Universal::LightCookieManager_Settings;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+LightCookieManager+Settings+AtlasSettings"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightCookieManager/Settings/AtlasSettings", feature = "UnityEngine+Rendering+Universal+LightCookieManager+Settings+AtlasSettings")]
    struct LightCookieManager_Settings_AtlasSettings {
        fields {
            pub resolution: crate::UnityEngine::Vector2Int,
            pub format: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
        }
        methods {
            inst fn get_isPow2() -> bool;
            inst fn get_isSquare() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightCookieManager+ShaderProperty")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightCookieManager/ShaderProperty", feature = "UnityEngine+Rendering+Universal+LightCookieManager+ShaderProperty")]
    class LightCookieManager_ShaderProperty: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightCookieManager+WorkMemory")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightCookieManager/WorkMemory", feature = "UnityEngine+Rendering+Universal+LightCookieManager+WorkMemory")]
    class LightCookieManager_WorkMemory: __il::Il2CppObject {
        fields {
            pub lightMappings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::Universal::LightCookieManager_LightCookieMapping>>,
            pub uvRects: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
        }
        methods {
            ctor fn New();
            inst fn Resize(_cordl_size: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightCookieManager+WorkSlice_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightCookieManager/WorkSlice`1", feature = "UnityEngine+Rendering+Universal+LightCookieManager+WorkSlice_1")]
    struct LightCookieManager_WorkSlice_1<T> {
        fields {
            pub m_Data: __il::Gc<__il::Il2CppArray<T>>,
            pub m_Start: i32,
            pub m_Length: i32,
        }
        methods {
            inst fn Sort(compare: __il::Gc<crate::System::Func_3<T, T, i32>>);
            inst fn _ctor_Il2CppArray_i32_0(src: __il::Gc<__il::Il2CppArray<T>>, srcLen: i32) = ".ctor";
            inst fn _ctor_i32_1(src: __il::Gc<__il::Il2CppArray<T>>, srcStart: i32, srcLen: i32) = ".ctor";
            inst fn get_Item(index: i32) -> T;
            inst fn get_capacity() -> i32;
            inst fn get_length() -> i32;
            inst fn set_Item(index: i32, value: T);
        }
    }
}
