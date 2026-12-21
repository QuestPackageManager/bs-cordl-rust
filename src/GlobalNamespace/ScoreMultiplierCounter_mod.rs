use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScoreMultiplierCounter")]
cordl_type! {
    #[il2cpp("", "ScoreMultiplierCounter", feature = "ScoreMultiplierCounter")]
    class ScoreMultiplierCounter: __il::Il2CppObject {
        fields {
            pub _multiplier: i32,
            pub _multiplierIncreaseProgress: i32,
            pub _multiplierIncreaseMaxProgress: i32,
        }
        types {
            #[cfg(feature = "ScoreMultiplierCounter+MultiplierEventType")]
            pub MultiplierEventType = crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType;
        }
        methods {
            ctor fn New();
            inst fn ProcessMultiplierEvent(multiplierEventType: crate::GlobalNamespace::ScoreMultiplierCounter_MultiplierEventType) -> bool;
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_multiplier() -> i32;
            inst fn get_normalizedProgress() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_ScoreMultiplierCounter+MultiplierEventType")]
cordl_type! {
    #[il2cpp("", "ScoreMultiplierCounter/MultiplierEventType")]
    enum ScoreMultiplierCounter_MultiplierEventType: i32 {
        Negative = 2i32,
        Neutral = 1i32,
        Positive = 0i32,
    }
}
