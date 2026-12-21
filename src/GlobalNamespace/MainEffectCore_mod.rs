use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectCore")]
cordl_type! {
    #[il2cpp("", "MainEffectCore", feature = "MainEffectCore")]
    class MainEffectCore: __il::Il2CppObject {
        consts {
            kMainEffectEnabledKeyword: &'static str = "MAIN_EFFECT_ENABLED";
        }
        methods {
            ctor fn New();
            static fn SetGlobalShaderValues(cmd: __il::Gc<crate::UnityEngine::Rendering::IBaseCommandBuffer>, baseColorBoost: f32, baseColorBoostThreshold: f32);
            static fn UpdateKeyword(cmd: __il::Gc<crate::UnityEngine::Rendering::IBaseCommandBuffer>, enabled: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
