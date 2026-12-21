use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EasedFloat")]
cordl_type! {
    #[il2cpp("", "EasedFloat", feature = "EasedFloat")]
    struct EasedFloat {
        fields {
            pub _decay: f32,
            pub _current: f32,
            pub _target: f32,
        }
        consts {
            kDefaultDurationSec: f32 = 0.3f32;
            kSnapEpsilon: f32 = 0.001f32;
            kTimeConstantsPerDuration: f32 = 6.9077554f32;
        }
        methods {
            inst fn SnapTo(value: f32);
            inst fn TryStep(deltaTime: f32) -> bool;
            inst fn _ctor(durationSec: f32) = ".ctor";
            inst fn get_current() -> f32;
            inst fn get_target() -> f32;
            inst fn set_target(value: f32);
        }
    }
}
