use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DrawingSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DrawingSettings", feature = "UnityEngine+Rendering+DrawingSettings")]
    struct DrawingSettings {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::DrawingSettings>,
        }
        fields {
            pub m_SortingSettings: crate::UnityEngine::Rendering::SortingSettings,
            pub shaderPassNames: crate::UnityEngine::Rendering::DrawingSettings__shaderPassNames_e__FixedBuffer,
            pub m_PerObjectData: crate::UnityEngine::Rendering::PerObjectData,
            pub m_Flags: crate::UnityEngine::Rendering::DrawRendererFlags,
            pub m_OverrideShaderID: i32,
            pub m_OverrideShaderPassIndex: i32,
            pub m_OverrideMaterialInstanceId: i32,
            pub m_OverrideMaterialPassIndex: i32,
            pub m_fallbackMaterialInstanceId: i32,
            pub m_MainLightIndex: i32,
            pub m_UseSrpBatcher: i32,
            pub m_LodCrossFadeStencilMask: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DrawingSettings+_shaderPassNames_e__FixedBuffer")]
            pub _shaderPassNames_e__FixedBuffer = crate::UnityEngine::Rendering::DrawingSettings__shaderPassNames_e__FixedBuffer;
        }
        methods {
            inst fn Equals_DrawingSettings0(other: crate::UnityEngine::Rendering::DrawingSettings) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetShaderPassName(index: i32) -> crate::UnityEngine::Rendering::ShaderTagId;
            inst fn SetShaderPassName(index: i32, shaderPassName: crate::UnityEngine::Rendering::ShaderTagId);
            inst fn _ctor(shaderPassName: crate::UnityEngine::Rendering::ShaderTagId, sortingSettings: crate::UnityEngine::Rendering::SortingSettings) = ".ctor";
            static fn op_Equality(left: crate::UnityEngine::Rendering::DrawingSettings, right: crate::UnityEngine::Rendering::DrawingSettings) -> bool;
            inst fn set_enableDynamicBatching(value: bool);
            inst fn set_enableInstancing(value: bool);
            inst fn set_lodCrossFadeStencilMask(value: i32);
            inst fn set_mainLightIndex(value: i32);
            inst fn set_overrideMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_overrideMaterialPassIndex(value: i32);
            inst fn set_overrideShader(value: __il::Gc<crate::UnityEngine::Shader>);
            inst fn set_overrideShaderPassIndex(value: i32);
            inst fn set_perObjectData(value: crate::UnityEngine::Rendering::PerObjectData);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+DrawingSettings+_shaderPassNames_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DrawingSettings/<shaderPassNames>e__FixedBuffer", feature = "UnityEngine+Rendering+DrawingSettings+_shaderPassNames_e__FixedBuffer")]
    struct DrawingSettings__shaderPassNames_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<60, u8>,
        }
    }
}
