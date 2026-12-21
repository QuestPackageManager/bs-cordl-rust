use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+VisualEffectControlPlayableBehaviour")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX", "VisualEffectControlPlayableBehaviour", feature = "UnityEngine+VFX+VisualEffectControlPlayableBehaviour")]
    class VisualEffectControlPlayableBehaviour: crate::UnityEngine::Playables::PlayableBehaviour {
        fields {
            pub _clipStart_k__BackingField: f64,
            pub _clipEnd_k__BackingField: f64,
            pub _scrubbing_k__BackingField: bool,
            pub _reinitEnter_k__BackingField: bool,
            pub _reinitExit_k__BackingField: bool,
            pub _startSeed_k__BackingField: u32,
            pub _events_k__BackingField: __il::Gc<__il::Il2CppArray<crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent>>,
            pub _clipEventsCount_k__BackingField: u32,
            pub _prewarmStepCount_k__BackingField: u32,
            pub _prewarmDeltaTime_k__BackingField: f32,
            pub _prewarmEvent_k__BackingField: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_clipEnd() -> f64;
            inst fn get_clipEventsCount() -> u32;
            inst fn get_clipStart() -> f64;
            inst fn get_events() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent>>;
            inst fn get_prewarmDeltaTime() -> f32;
            inst fn get_prewarmEvent() -> __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>;
            inst fn get_prewarmStepCount() -> u32;
            inst fn get_reinitEnter() -> bool;
            inst fn get_reinitExit() -> bool;
            inst fn get_scrubbing() -> bool;
            inst fn get_startSeed() -> u32;
            inst fn set_clipEnd(value: f64);
            inst fn set_clipEventsCount(value: u32);
            inst fn set_clipStart(value: f64);
            inst fn set_events(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::VFX::VisualEffectPlayableSerializedEvent>>);
            inst fn set_prewarmDeltaTime(value: f32);
            inst fn set_prewarmEvent(value: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>);
            inst fn set_prewarmStepCount(value: u32);
            inst fn set_reinitEnter(value: bool);
            inst fn set_reinitExit(value: bool);
            inst fn set_scrubbing(value: bool);
            inst fn set_startSeed(value: u32);
        }
    }
}
