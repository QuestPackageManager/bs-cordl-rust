use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TextureGradient")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TextureGradient", feature = "UnityEngine+Rendering+TextureGradient")]
    class TextureGradient: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _textureSize_k__BackingField: i32,
            pub m_Gradient: __il::Gc<crate::UnityEngine::Gradient>,
            pub m_Texture: __il::Gc<crate::UnityEngine::Texture2D>,
            pub m_RequestedTextureSize: i32,
            pub m_IsTextureDirty: bool,
            pub m_Precise: bool,
            pub mode: crate::UnityEngine::GradientMode,
            pub colorSpace: crate::UnityEngine::ColorSpace,
        }
        methods {
            inst fn Dispose();
            inst fn Evaluate(_cordl_time: f32) -> crate::UnityEngine::Color;
            inst fn GetTexture() -> __il::Gc<crate::UnityEngine::Texture2D>;
            static fn GetTextureFormat() -> crate::UnityEngine::Experimental::Rendering::GraphicsFormat;
            ctor fn New_Gradient0(baseCurve: __il::Gc<crate::UnityEngine::Gradient>);
            ctor fn New_Il2CppArray_Il2CppArray_GradientMode_ColorSpace_i32__cordl_bool1(colorKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientColorKey>>, alphaKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientAlphaKey>>, mode: crate::UnityEngine::GradientMode, colorSpace: crate::UnityEngine::ColorSpace, requestedTextureSize: i32, precise: bool);
            inst fn Rebuild(colorKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientColorKey>>, alphaKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientAlphaKey>>, mode: crate::UnityEngine::GradientMode, colorSpace: crate::UnityEngine::ColorSpace, requestedTextureSize: i32, precise: bool);
            inst fn Release();
            inst fn SetDirty();
            inst fn SetKeys(colorKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientColorKey>>, alphaKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientAlphaKey>>, mode: crate::UnityEngine::GradientMode, colorSpace: crate::UnityEngine::ColorSpace);
            inst fn _ctor_Gradient0(baseCurve: __il::Gc<crate::UnityEngine::Gradient>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray_GradientMode_ColorSpace_i32__cordl_bool1(colorKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientColorKey>>, alphaKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientAlphaKey>>, mode: crate::UnityEngine::GradientMode, colorSpace: crate::UnityEngine::ColorSpace, requestedTextureSize: i32, precise: bool) = ".ctor";
            inst fn get_alphaKeys() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientAlphaKey>>;
            inst fn get_colorKeys() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::GradientColorKey>>;
            inst fn get_textureSize() -> i32;
            inst fn set_textureSize(value: i32);
        }
    }
}
