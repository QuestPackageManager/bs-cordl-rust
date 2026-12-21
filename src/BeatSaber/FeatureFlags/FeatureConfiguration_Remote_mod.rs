use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureConfiguration+Remote")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "FeatureConfiguration/Remote", feature = "BeatSaber+FeatureFlags+FeatureConfiguration+Remote")]
    class FeatureConfiguration_Remote: crate::BeatSaber::FeatureFlags::FeatureConfiguration {
        fields {
            pub feature: __il::Gc<__il::Il2CppString>,
            pub defaultValue: bool,
        }
        methods {
            ctor fn New(feature: __il::Gc<__il::Il2CppString>, defaultValue: bool);
            inst fn _ctor(feature: __il::Gc<__il::Il2CppString>, defaultValue: bool) = ".ctor";
        }
    }
}
