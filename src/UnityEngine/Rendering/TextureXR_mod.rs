use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+TextureXR")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "TextureXR", feature = "UnityEngine+Rendering+TextureXR")]
    class TextureXR: __il::Il2CppObject {
        methods {
            static fn CreateBlackTexture3D(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Texture3D>;
            static fn CreateBlackUIntTextureArray(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, clearR32_UIntShader: __il::Gc<crate::UnityEngine::ComputeShader>) -> __il::Gc<crate::UnityEngine::Texture>;
            static fn CreateBlackUintTexture(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, clearR32_UIntShader: __il::Gc<crate::UnityEngine::ComputeShader>) -> __il::Gc<crate::UnityEngine::Texture>;
            static fn CreateTexture2DArrayFromTexture2D(source: __il::Gc<crate::UnityEngine::Texture2D>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Texture2DArray>;
            static fn GetBlackTexture() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            static fn GetBlackTexture3D() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            static fn GetBlackTextureArray() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            static fn GetBlackUIntTexture() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            static fn GetClearTexture() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            static fn GetMagentaTexture() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            static fn GetWhiteTexture() -> __il::Gc<crate::UnityEngine::Rendering::RTHandle>;
            static fn Initialize(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, clearR32_UIntShader: __il::Gc<crate::UnityEngine::ComputeShader>);
            static fn get_dimension() -> crate::UnityEngine::Rendering::TextureDimension;
            static fn get_slices() -> i32;
            static fn get_useTexArray() -> bool;
            static fn set_maxViews(value: i32);
        }
    }
}
