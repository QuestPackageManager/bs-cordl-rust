use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureConfiguration+Hardcoded")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "FeatureConfiguration/Hardcoded", feature = "BeatSaber+FeatureFlags+FeatureConfiguration+Hardcoded")]
    class FeatureConfiguration_Hardcoded: crate::BeatSaber::FeatureFlags::FeatureConfiguration {
        fields {
            pub value: bool,
        }
        methods {
            ctor fn New(value: bool);
            inst fn _ctor(value: bool) = ".ctor";
        }
    }
}
