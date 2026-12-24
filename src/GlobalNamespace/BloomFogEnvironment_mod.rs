use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomFogEnvironment")]
cordl_type! {
    #[il2cpp("", "BloomFogEnvironment", feature = "BloomFogEnvironment")]
    class BloomFogEnvironment: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _bloomFog: __il::Gc<crate::GlobalNamespace::BloomFogSO>,
            pub _fogParams: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>,
        }
        methods {
            ctor fn New();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
            inst fn get_fogParams() -> __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>;
        }
    }
}
