use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessUtils", feature = "UnityEngine+Rendering+Universal+PostProcessUtils")]
    class PostProcessUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+PostProcessUtils+ShaderConstants")]
            pub ShaderConstants = crate::UnityEngine::Rendering::Universal::PostProcessUtils_ShaderConstants;
        }
        methods {
            static fn ConfigureDithering_Camera_Material0(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>, index: i32, camera: __il::Gc<crate::UnityEngine::Camera>, material: __il::Gc<crate::UnityEngine::Material>) -> i32 = "ConfigureDithering";
            static fn ConfigureDithering_i32_i32_Material1(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>, index: i32, cameraPixelWidth: i32, cameraPixelHeight: i32, material: __il::Gc<crate::UnityEngine::Material>) -> i32 = "ConfigureDithering";
            static fn ConfigureFilmGrain_Camera_Material0(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>, settings: __il::Gc<crate::UnityEngine::Rendering::Universal::FilmGrain>, camera: __il::Gc<crate::UnityEngine::Camera>, material: __il::Gc<crate::UnityEngine::Material>) = "ConfigureFilmGrain";
            static fn ConfigureFilmGrain_i32_i32_Material1(data: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>, settings: __il::Gc<crate::UnityEngine::Rendering::Universal::FilmGrain>, cameraPixelWidth: i32, cameraPixelHeight: i32, material: __il::Gc<crate::UnityEngine::Material>) = "ConfigureFilmGrain";
            static fn SetSourceSize_CommandBuffer_RTHandle3(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "SetSourceSize";
            static fn SetSourceSize_CommandBuffer_f32_f32_RenderTexture1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, width: f32, height: f32, rt: __il::Gc<crate::UnityEngine::RenderTexture>) = "SetSourceSize";
            static fn SetSourceSize_RasterCommandBuffer_RTHandle2(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>) = "SetSourceSize";
            static fn SetSourceSize_RasterCommandBuffer_f32_f32_RenderTexture0(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, width: f32, height: f32, rt: __il::Gc<crate::UnityEngine::RenderTexture>) = "SetSourceSize";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessUtils+ShaderConstants")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessUtils/ShaderConstants", feature = "UnityEngine+Rendering+Universal+PostProcessUtils+ShaderConstants")]
    class PostProcessUtils_ShaderConstants: __il::Il2CppObject {}
}
