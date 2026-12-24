use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomFogParamsAnimator")]
cordl_type! {
    #[il2cpp("", "BloomFogParamsAnimator", feature = "BloomFogParamsAnimator")]
    class BloomFogParamsAnimator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _bloomFog: __il::Gc<crate::GlobalNamespace::BloomFogSO>,
        }
        methods {
            inst fn AnimateBloomFogParamsChange(envFogParams: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>, duration: f32);
            inst fn AnimationCoroutine(envFogParams: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>, duration: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetDefaultBloomFogParams() -> __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>;
            ctor fn New();
            inst fn SetBloomFogParamsChange(envFogParams: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>, transition: f32);
            inst fn SetDefaultBloomFogParams(newDefaultBloomFogParams: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>);
            inst fn _ctor() = ".ctor";
        }
    }
}
