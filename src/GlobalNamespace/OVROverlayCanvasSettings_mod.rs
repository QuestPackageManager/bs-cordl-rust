use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVROverlayCanvasSettings")]
cordl_type! {
    #[il2cpp("", "OVROverlayCanvasSettings", feature = "OVROverlayCanvasSettings")]
    class OVROverlayCanvasSettings: crate::GlobalNamespace::OVRRuntimeAssetsBase, marker = UnityObject {
        fields {
            pub _overrideCanvasShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _transparentImposterShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _opaqueImposterShader: __il::Gc<crate::UnityEngine::Shader>,
            pub _overrideDefaultCanvasMaterial: bool,
        }
        consts {
            kAssetName: &'static str = "OVROverlayCanvasSettings";
            kBuiltInOpaqueShaderName: &'static str = "UI/Prerendered Opaque";
            kBuiltInTransparentShaderName: &'static str = "UI/Prerendered";
            kOverrideUiShaderName: &'static str = "UI/Default Correct";
            kUrpOpaqueShaderName: &'static str = "URP/UI/Prerendered Opaque";
            kUrpTransparentShaderName: &'static str = "URP/UI/Prerendered";
        }
        methods {
            inst fn ApplyGlobalSettings();
            inst fn EnsureInitialized();
            static fn EnsureShaderInitialized(shader: __il::ByRefMut<__il::Gc<crate::UnityEngine::Shader>>, shaderName: __il::Gc<__il::Il2CppString>, replaceShaderName: __il::Gc<__il::Il2CppString>);
            static fn GetOverlayCanvasSettings() -> __il::Gc<crate::GlobalNamespace::OVROverlayCanvasSettings>;
            inst fn GetShader(drawMode: crate::GlobalNamespace::OVROverlayCanvas_DrawMode) -> __il::Gc<crate::UnityEngine::Shader>;
            ctor fn New();
            inst fn OnValidate();
            static fn UsingBuiltInRenderPipeline() -> bool;
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::GlobalNamespace::OVROverlayCanvasSettings>;
        }
    }
}
