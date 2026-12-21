use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectSO")]
cordl_type! {
    #[il2cpp("", "MainEffectSO", feature = "MainEffectSO")]
    class MainEffectSO: crate::GlobalNamespace::PersistentScriptableObject {
        methods {
            ctor fn New();
            virtual(7) fn PostRender(fade: f32);
            virtual(5) fn PreRender();
            virtual(6) fn Render(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>, fade: f32);
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_hasPostProcessEffect() -> bool;
        }
    }
}
