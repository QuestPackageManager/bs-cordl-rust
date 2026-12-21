use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextShaderUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextShaderUtilities", feature = "UnityEngine+TextCore+Text+TextShaderUtilities")]
    class TextShaderUtilities: __il::Il2CppObject {
        methods {
            static fn GetShaderPropertyIDs();
            static fn get_ShaderRef_MobileBitmap() -> __il::Gc<crate::UnityEngine::Shader>;
            static fn get_ShaderRef_MobileSDF() -> __il::Gc<crate::UnityEngine::Shader>;
            static fn get_ShaderRef_MobileSDF_IMGUI() -> __il::Gc<crate::UnityEngine::Shader>;
            static fn get_ShaderRef_Sprite() -> __il::Gc<crate::UnityEngine::Shader>;
        }
    }
}
