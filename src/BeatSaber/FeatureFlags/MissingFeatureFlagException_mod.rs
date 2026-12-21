use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+MissingFeatureFlagException")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "MissingFeatureFlagException", feature = "BeatSaber+FeatureFlags+MissingFeatureFlagException")]
    class MissingFeatureFlagException: crate::System::Exception {
        methods {
            ctor fn New(message: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(message: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
