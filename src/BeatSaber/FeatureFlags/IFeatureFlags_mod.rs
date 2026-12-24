use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+IFeatureFlags")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "IFeatureFlags", feature = "BeatSaber+FeatureFlags+IFeatureFlags")]
    interface IFeatureFlags, contract = IFeatureFlags_Methods {
        methods {
            virtual(0) fn GetConfiguration() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<crate::BeatSaber::FeatureFlags::Feature, __il::Gc<crate::BeatSaber::FeatureFlags::FeatureConfiguration>>>;
        }
    }
}
