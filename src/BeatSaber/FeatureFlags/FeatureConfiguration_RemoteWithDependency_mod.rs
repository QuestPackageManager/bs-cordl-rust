use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+FeatureFlags+FeatureConfiguration+RemoteWithDependency")]
cordl_type! {
    #[il2cpp("BeatSaber.FeatureFlags", "FeatureConfiguration/RemoteWithDependency", feature = "BeatSaber+FeatureFlags+FeatureConfiguration+RemoteWithDependency")]
    class FeatureConfiguration_RemoteWithDependency: crate::BeatSaber::FeatureFlags::FeatureConfiguration_Remote, fields_at = 0x1c {
        fields {
            pub dependency: crate::BeatSaber::FeatureFlags::Feature,
        }
        methods {
            ctor fn New(feature: __il::Gc<__il::Il2CppString>, defaultValue: bool, dependency: crate::BeatSaber::FeatureFlags::Feature);
            inst fn _ctor(feature: __il::Gc<__il::Il2CppString>, defaultValue: bool, dependency: crate::BeatSaber::FeatureFlags::Feature) = ".ctor";
        }
    }
}
