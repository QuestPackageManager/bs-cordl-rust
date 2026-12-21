use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+MockFeatureFlagService")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "MockFeatureFlagService", feature = "BeatSaber+FeatureFlags+MockFeatureFlagService")]
    class MockFeatureFlagService: __il::Il2CppObject {
        implements {
            crate::BeatSaber::FeatureFlags::IFeatureFlagService,
            crate::Zenject::IInitializable,
        }
        fields {
            pub _enabledFeatures: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::BeatSaber::FeatureFlags::Feature, bool>>,
        }
        methods {
            inst fn Initialize();
            inst fn IsFeatureEnabled(feature: crate::BeatSaber::FeatureFlags::Feature) -> crate::System::Nullable_1<bool>;
            inst fn IsFeatureEnabledAsync(feature: crate::BeatSaber::FeatureFlags::Feature) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            inst fn SetFeatureEnabled(feature: crate::BeatSaber::FeatureFlags::Feature, enabled: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
