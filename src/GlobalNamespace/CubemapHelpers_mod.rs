use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CubemapHelpers")]
cordl_type! {
    #[il2cpp("", "CubemapHelpers", feature = "CubemapHelpers")]
    class CubemapHelpers: __il::Il2CppObject {
        consts {
            kCubemapDownsamplePass: i32 = 0i32;
            kCubemapHelpersShaderName: &'static str = "Hidden/CubemapHelpers";
            kCubemapTo2DTexturePass: i32 = 1i32;
        }
        methods {
            static fn Create2DTextureFromCubemap(src: __il::Gc<crate::UnityEngine::RenderTexture>) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            static fn CreateDownsampledCubemap(src: __il::Gc<crate::UnityEngine::RenderTexture>, count: i32) -> __il::Gc<crate::UnityEngine::RenderTexture>;
            static fn Downsample(src: __il::Gc<crate::UnityEngine::Texture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>);
            static fn DrawCubemapFace(cubemap: __il::Gc<crate::UnityEngine::Texture>, cubemapFace: crate::UnityEngine::CubemapFace);
            static fn get_cubemapHelpersMaterial() -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
