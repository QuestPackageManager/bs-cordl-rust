use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TubeLightBehaviour")]
cordl_type! {
    #[il2cpp("", "TubeLightBehaviour", feature = "TubeLightBehaviour")]
    class TubeLightBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub _noPredefinedStartValue: bool,
            pub startColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub endColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub blend: f32,
            pub _initialized: bool,
            pub _originalColor: crate::UnityEngine::Color,
            pub _tubeLights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>>>,
            pub _directionalLights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DirectionalLight>>>,
            pub started: bool,
            pub _firstFrameColor: crate::UnityEngine::Color,
        }
        types {
            #[cfg(feature = "TubeLightBehaviour+ParameterType")]
            pub ParameterType = crate::GlobalNamespace::TubeLightBehaviour_ParameterType;
        }
        methods {
            ctor fn New();
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_TubeLightBehaviour+ParameterType")]
cordl_type! {
    #[il2cpp("", "TubeLightBehaviour/ParameterType")]
    enum TubeLightBehaviour_ParameterType: i32 {
        References = 1i32,
        Values = 0i32,
    }
}
