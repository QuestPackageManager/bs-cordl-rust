use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HDROutputUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HDROutputUtils", feature = "UnityEngine+Rendering+HDROutputUtils")]
    class HDROutputUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+HDROutputUtils+HDRDisplayInformation")]
            pub HDRDisplayInformation = crate::UnityEngine::Rendering::HDROutputUtils_HDRDisplayInformation;
            #[cfg(feature = "UnityEngine+Rendering+HDROutputUtils+Operation")]
            pub Operation = crate::UnityEngine::Rendering::HDROutputUtils_Operation;
            #[cfg(feature = "UnityEngine+Rendering+HDROutputUtils+ShaderKeywords")]
            pub ShaderKeywords = crate::UnityEngine::Rendering::HDROutputUtils_ShaderKeywords;
            #[cfg(feature = "UnityEngine+Rendering+HDROutputUtils+ShaderPropertyId")]
            pub ShaderPropertyId = crate::UnityEngine::Rendering::HDROutputUtils_ShaderPropertyId;
        }
        methods {
            static fn ConfigureHDROutput_ComputeShader_ColorGamut_HDROutputUtils_Operation3(computeShader: __il::Gc<crate::UnityEngine::ComputeShader>, gamut: crate::UnityEngine::ColorGamut, operations: crate::UnityEngine::Rendering::HDROutputUtils_Operation) = "ConfigureHDROutput";
            static fn ConfigureHDROutput_MaterialPropertyBlock_ColorGamut1(properties: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, gamut: crate::UnityEngine::ColorGamut) = "ConfigureHDROutput";
            static fn ConfigureHDROutput_Material_ColorGamut_HDROutputUtils_Operation0(material: __il::Gc<crate::UnityEngine::Material>, gamut: crate::UnityEngine::ColorGamut, operations: crate::UnityEngine::Rendering::HDROutputUtils_Operation) = "ConfigureHDROutput";
            static fn ConfigureHDROutput_Material_HDROutputUtils_Operation2(material: __il::Gc<crate::UnityEngine::Material>, operations: crate::UnityEngine::Rendering::HDROutputUtils_Operation) = "ConfigureHDROutput";
            static fn GetColorEncodingForGamut(gamut: crate::UnityEngine::ColorGamut, encoding: __il::ByRefMut<i32>) -> bool;
            static fn GetColorSpaceForGamut(gamut: crate::UnityEngine::ColorGamut, colorspace: __il::ByRefMut<i32>) -> bool;
            static fn IsShaderVariantValid(shaderKeywordSet: crate::UnityEngine::Rendering::ShaderKeywordSet, isHDREnabled: bool) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HDROutputUtils+HDRDisplayInformation")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HDROutputUtils/HDRDisplayInformation", feature = "UnityEngine+Rendering+HDROutputUtils+HDRDisplayInformation")]
    struct HDROutputUtils_HDRDisplayInformation {
        fields {
            pub maxFullFrameToneMapLuminance: i32,
            pub maxToneMapLuminance: i32,
            pub minToneMapLuminance: i32,
            pub paperWhiteNits: f32,
        }
        methods {
            inst fn _ctor(maxFullFrameToneMapLuminance: i32, maxToneMapLuminance: i32, minToneMapLuminance: i32, hdrPaperWhiteNits: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HDROutputUtils+Operation")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HDROutputUtils/Operation")]
    enum HDROutputUtils_Operation: i32 {
        ColorConversion = 1i32,
        ColorEncoding = 2i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HDROutputUtils+ShaderKeywords")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HDROutputUtils/ShaderKeywords", feature = "UnityEngine+Rendering+HDROutputUtils+ShaderKeywords")]
    class HDROutputUtils_ShaderKeywords: __il::Il2CppObject {
        consts {
            HDR_COLORSPACE_CONVERSION: &'static str = "HDR_COLORSPACE_CONVERSION";
            HDR_COLORSPACE_CONVERSION_AND_ENCODING: &'static str = "HDR_COLORSPACE_CONVERSION_AND_ENCODING";
            HDR_ENCODING: &'static str = "HDR_ENCODING";
            HDR_INPUT: &'static str = "HDR_INPUT";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+HDROutputUtils+ShaderPropertyId")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "HDROutputUtils/ShaderPropertyId", feature = "UnityEngine+Rendering+HDROutputUtils+ShaderPropertyId")]
    class HDROutputUtils_ShaderPropertyId: __il::Il2CppObject {}
}
