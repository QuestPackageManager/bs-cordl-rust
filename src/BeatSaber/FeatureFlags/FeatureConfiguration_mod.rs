use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureConfiguration")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "FeatureConfiguration", feature = "BeatSaber+FeatureFlags+FeatureConfiguration")]
    class FeatureConfiguration: __il::Il2CppObject, contract = FeatureConfiguration_Methods {
        types {
            #[cfg(feature = "BeatSaber+FeatureFlags+FeatureConfiguration+Hardcoded")]
            pub Hardcoded = crate::BeatSaber::FeatureFlags::FeatureConfiguration_Hardcoded;
            #[cfg(feature = "BeatSaber+FeatureFlags+FeatureConfiguration+Remote")]
            pub Remote = crate::BeatSaber::FeatureFlags::FeatureConfiguration_Remote;
            #[cfg(feature = "BeatSaber+FeatureFlags+FeatureConfiguration+RemoteWithDependency")]
            pub RemoteWithDependency = crate::BeatSaber::FeatureFlags::FeatureConfiguration_RemoteWithDependency;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
