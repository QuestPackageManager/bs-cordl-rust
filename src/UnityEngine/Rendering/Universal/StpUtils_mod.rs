use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+StpUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "StpUtils", feature = "UnityEngine+Rendering+Universal+StpUtils")]
    class StpUtils: __il::Il2CppObject {
        methods {
            static fn CalculateJitter(frameIndex: i32, jitter: __il::ByRefMut<crate::UnityEngine::Vector2>, allowScaling: __il::ByRefMut<bool>);
            static fn Execute(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, inputColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, inputDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, inputMotion: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, noiseTexture: __il::Gc<crate::UnityEngine::Texture2D>);
            static fn PopulateStpConfig(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, inputColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, inputDepth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, inputMotion: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, debugViewIndex: i32, debugView: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, destination: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, noiseTexture: __il::Gc<crate::UnityEngine::Texture2D>, config: __il::ByRefMut<crate::UnityEngine::Rendering::STP_Config>);
        }
    }
}
