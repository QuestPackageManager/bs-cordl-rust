use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectController")]
cordl_type! {
    #[il2cpp("", "MainEffectController", feature = "MainEffectController")]
    class MainEffectController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _mainEffectContainer: __il::Gc<crate::GlobalNamespace::MainEffectContainerSO>,
            pub _fadeValue: __il::Gc<crate::GlobalNamespace::FloatSO>,
            pub afterImageEffectEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub _imageEffectController: __il::Gc<crate::GlobalNamespace::ImageEffectController>,
        }
        methods {
            inst fn ImageEffectControllerCallback(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn LazySetupImageEffectController();
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnPostRender();
            inst fn OnPreRender();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
            inst fn add_afterImageEffectEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::RenderTexture>>>);
            inst fn get_container() -> __il::Gc<crate::GlobalNamespace::MainEffectContainerSO>;
            inst fn get_fadeValue() -> f32;
            inst fn remove_afterImageEffectEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::RenderTexture>>>);
        }
    }
}
