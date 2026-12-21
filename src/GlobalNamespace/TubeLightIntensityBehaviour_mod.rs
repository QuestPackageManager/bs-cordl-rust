use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TubeLightIntensityBehaviour")]
cordl_type! {
    #[il2cpp("", "TubeLightIntensityBehaviour", feature = "TubeLightIntensityBehaviour")]
    class TubeLightIntensityBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub _noPredefinedStartValue: bool,
            pub _startLightIntensity: f32,
            pub _startLaserIntensity: f32,
            pub _endLightIntensity: f32,
            pub _endLaserIntensity: f32,
            pub _disableWhenFinished: bool,
            pub _blend: f32,
            pub _initialized: bool,
            pub _originalLightIntensity: f32,
            pub _originalLaserIntensity: f32,
            pub _tubeLights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::TubeBloomPrePassLight>>>,
            pub _directionalLights: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DirectionalLight>>>,
            pub _started: bool,
            pub _finished: bool,
            pub _firstFrameLightIntensity: f32,
            pub _firstFrameLaserIntensity: f32,
        }
        methods {
            inst fn EnableObjects(on: bool);
            ctor fn New();
            virtual(16) fn OnPlayableDestroy(playable: crate::UnityEngine::Playables::Playable);
            virtual(20) fn ProcessFrame(playable: crate::UnityEngine::Playables::Playable, info: crate::UnityEngine::Playables::FrameData, playerData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
