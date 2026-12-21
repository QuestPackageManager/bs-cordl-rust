use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomFogParamsBehaviour")]
cordl_type! {
    #[il2cpp("", "BloomFogParamsBehaviour", feature = "BloomFogParamsBehaviour")]
    class BloomFogParamsBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub _bloomFogParams: __il::Gc<crate::GlobalNamespace::BloomFogEnvironmentParams>,
            pub _blend: f32,
            pub _bloomFog: __il::Gc<crate::GlobalNamespace::BloomFogSO>,
            pub _initialized: bool,
        }
        methods {
            ctor fn New();
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
