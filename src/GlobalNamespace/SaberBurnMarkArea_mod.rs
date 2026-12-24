use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberBurnMarkArea")]
cordl_type! {
    #[il2cpp("", "SaberBurnMarkArea", feature = "SaberBurnMarkArea")]
    class SaberBurnMarkArea: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _textureWidth: i32,
            pub _textureHeight: i32,
            pub _burnMarksFadeOutDurationSeconds: f32,
            pub _fadeOutShader: __il::Gc<crate::UnityEngine::Shader>,
            pub kBufferNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _bounds: crate::UnityEngine::Bounds,
            pub _aspectXZ: f32,
            pub _renderMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _fadeOutMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub _sabers: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::Saber>>>,
            pub _saberColors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub _prevBurnMarkPos: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
            pub _prevBurnMarkPosValid: __il::Gc<__il::Il2CppArray<bool>>,
            pub _renderTextures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub _disableBlitTimer: f32,
            pub _anyActive: bool,
        }
        consts {
            kBufferCount: i32 = 2i32;
            kSaberCount: i32 = 2i32;
            kStrokeRadiusNormalized: f32 = 0.05f32;
        }
        methods {
            static fn GetBurnMarkPos(transform: __il::Gc<crate::UnityEngine::Transform>, bounds: __il::ByRef<crate::UnityEngine::Bounds>, plane: __il::ByRef<crate::UnityEngine::Plane>, bladeBottomPos: crate::UnityEngine::Vector3, bladeTopPos: crate::UnityEngine::Vector3, burnMarkPos: __il::ByRefMut<crate::UnityEngine::Vector3>) -> bool;
            inst fn Initialize(settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>, saberManager: __il::Gc<crate::GlobalNamespace::SaberManager>, colorManager: __il::Gc<crate::GlobalNamespace::ColorManager>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn WorldToNormalized(worldPos: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector2;
            inst fn _ctor() = ".ctor";
        }
    }
}
