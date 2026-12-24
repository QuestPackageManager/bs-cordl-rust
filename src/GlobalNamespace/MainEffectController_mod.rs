use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectController")]
cordl_type! {
    #[il2cpp("", "MainEffectController", feature = "MainEffectController")]
    class MainEffectController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _mainEffectContainer: __il::Gc<crate::GlobalNamespace::MainEffectContainerSO>,
            pub _fadeValue: __il::Gc<crate::GlobalNamespace::FloatSO>,
            pub _mainEffectRenderData: __il::Gc<crate::GlobalNamespace::MainEffectRenderData>,
            pub afterImageEffectEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::RenderTexture>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn add_afterImageEffectEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::RenderTexture>>>);
            inst fn get_container() -> __il::Gc<crate::GlobalNamespace::MainEffectContainerSO>;
            inst fn get_fadeValue() -> f32;
            inst fn get_renderData() -> __il::Gc<crate::GlobalNamespace::MainEffectRenderData>;
            inst fn remove_afterImageEffectEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::RenderTexture>>>);
        }
    }
}
