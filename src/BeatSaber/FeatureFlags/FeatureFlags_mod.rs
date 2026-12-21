use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureFlags")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "FeatureFlags", feature = "BeatSaber+FeatureFlags+FeatureFlags")]
    class FeatureFlags: __il::Il2CppObject {
        implements {
            crate::BeatSaber::FeatureFlags::IFeatureFlags,
        }
        fields {
            pub _configurations: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::BeatSaber::FeatureFlags::Feature, __il::Gc<crate::BeatSaber::FeatureFlags::FeatureConfiguration>>>,
        }
        methods {
            inst fn GetConfiguration() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<crate::BeatSaber::FeatureFlags::Feature, __il::Gc<crate::BeatSaber::FeatureFlags::FeatureConfiguration>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
