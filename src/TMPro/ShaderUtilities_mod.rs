use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+ShaderUtilities")]
cordl_type! {
    #[il2cpp("TMPro", "ShaderUtilities", feature = "TMPro+ShaderUtilities")]
    class ShaderUtilities: __il::Il2CppObject {
        methods {
            static fn ComputePaddingForProperties(mat: __il::Gc<crate::UnityEngine::Material>) -> f32;
            static fn GetFontExtent(material: __il::Gc<crate::UnityEngine::Material>) -> crate::UnityEngine::Vector4;
            static fn GetPadding_Il2CppArray1(materials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>, enableExtraPadding: bool, isBold: bool) -> f32 = "GetPadding";
            static fn GetPadding_Material0(material: __il::Gc<crate::UnityEngine::Material>, enableExtraPadding: bool, isBold: bool) -> f32 = "GetPadding";
            static fn GetShaderPropertyIDs();
            static fn IsMaskingEnabled(material: __il::Gc<crate::UnityEngine::Material>) -> bool;
            static fn UpdateShaderRatios(mat: __il::Gc<crate::UnityEngine::Material>);
            static fn get_ShaderRef_MobileBitmap() -> __il::Gc<crate::UnityEngine::Shader>;
            static fn get_ShaderRef_MobileSDF() -> __il::Gc<crate::UnityEngine::Shader>;
        }
    }
}
