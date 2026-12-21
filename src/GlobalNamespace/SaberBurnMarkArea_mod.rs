use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberBurnMarkArea")]
cordl_type! {
    #[il2cpp("", "SaberBurnMarkArea", feature = "SaberBurnMarkArea")]
    class SaberBurnMarkArea: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _saberBurnMarkLinePrefab: __il::Gc<crate::UnityEngine::LineRenderer>,
            pub _blackMarkLineRandomOffset: f32,
            pub _textureWidth: i32,
            pub _textureHeight: i32,
            pub _burnMarksFadeOutStrength: f32,
            pub _fadeOutShader: __il::Gc<crate::UnityEngine::Shader>,
            pub kBufferNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _random: __il::Gc<crate::System::Random>,
            pub _bounds: crate::UnityEngine::Bounds,
            pub _renderMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _fadeOutMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _linePoints: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub _sabers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::Saber>>>,
            pub _lineRenderers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::LineRenderer>>>,
            pub _prevBurnMarkPos: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub _prevBurnMarkPosValid: __il::Gc<__il::Il2CppArray<bool>>,
            pub _renderTextures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub _commandBuffers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::CommandBuffer>>>,
            pub _currentCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub _disableBlitTimer: f32,
        }
        consts {
            kBufferCount: i32 = 2i32;
            kDisableBlitAfterSecondsThreshold: f32 = 5f32;
            kSaberCount: i32 = 2i32;
        }
        methods {
            static fn GetBurnMarkPos(transform: __il::Gc<crate::UnityEngine::Transform>, bounds: __il::ByRef<crate::UnityEngine::Bounds>, plane: __il::ByRef<crate::UnityEngine::Plane>, bladeBottomPos: crate::UnityEngine::Vector3, bladeTopPos: crate::UnityEngine::Vector3, burnMarkPos: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn Initialize(settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
        }
    }
}
