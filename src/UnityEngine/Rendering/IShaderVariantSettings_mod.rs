use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IShaderVariantSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IShaderVariantSettings", feature = "UnityEngine+Rendering+IShaderVariantSettings")]
    interface IShaderVariantSettings, contract = IShaderVariantSettings_Methods {
        methods {
            virtual(2) fn get_exportShaderVariants() -> bool;
            virtual(0) fn get_shaderVariantLogLevel() -> crate::UnityEngine::Rendering::ShaderVariantLogLevel;
            virtual(4) fn get_stripDebugVariants() -> bool;
            virtual(3) fn set_exportShaderVariants(value: bool);
            virtual(1) fn set_shaderVariantLogLevel(value: crate::UnityEngine::Rendering::ShaderVariantLogLevel);
            virtual(5) fn set_stripDebugVariants(value: bool);
        }
    }
}
