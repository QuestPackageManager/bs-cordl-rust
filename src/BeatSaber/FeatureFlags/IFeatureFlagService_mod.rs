use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+IFeatureFlagService")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "IFeatureFlagService", feature = "BeatSaber+FeatureFlags+IFeatureFlagService")]
    interface IFeatureFlagService, contract = IFeatureFlagService_Methods {
        methods {
            virtual(0) fn IsFeatureEnabled(feature: crate::BeatSaber::FeatureFlags::Feature) -> crate::System::Nullable_1<bool>;
            virtual(1) fn IsFeatureEnabledAsync(feature: crate::BeatSaber::FeatureFlags::Feature) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
        }
    }
}
