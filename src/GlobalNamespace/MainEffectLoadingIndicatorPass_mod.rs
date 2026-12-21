use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectLoadingIndicatorPass")]
cordl_type! {
    #[il2cpp("", "MainEffectLoadingIndicatorPass", feature = "MainEffectLoadingIndicatorPass")]
    class MainEffectLoadingIndicatorPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub _spinnerMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _secSinceShown_k__BackingField: f32,
        }
        consts {
            kDistanceM: f32 = 0.75f32;
            kHalfSizeM: f32 = 0.075f32;
            kOffsetDownM: f32 = 0.29f32;
            kOffsetRightM: f32 = 0.28f32;
            kSpinnerVertexCount: i32 = 6i32;
        }
        types {
            #[cfg(feature = "MainEffectLoadingIndicatorPass+PassData")]
            pub PassData = crate::GlobalNamespace::MainEffectLoadingIndicatorPass_PassData;
        }
        methods {
            inst fn Dispose();
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, shader: __il::Gc<crate::UnityEngine::Shader>, spinnerTexture: __il::Gc<crate::UnityEngine::Texture2D>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, shader: __il::Gc<crate::UnityEngine::Shader>, spinnerTexture: __il::Gc<crate::UnityEngine::Texture2D>) = ".ctor";
            inst fn get_secSinceShown() -> f32;
            inst fn set_secSinceShown(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_MainEffectLoadingIndicatorPass+PassData")]
cordl_type! {
    #[il2cpp("", "MainEffectLoadingIndicatorPass/PassData", feature = "MainEffectLoadingIndicatorPass+PassData")]
    class MainEffectLoadingIndicatorPass_PassData: __il::Il2CppObject {
        fields {
            pub spinnerMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub secSinceShown: f32,
            pub positionWS: crate::UnityEngine::Vector4,
            pub rightWS: crate::UnityEngine::Vector4,
            pub upWS: crate::UnityEngine::Vector4,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
