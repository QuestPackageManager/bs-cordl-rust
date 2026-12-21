use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DefaultEnvironmentEvents")]
cordl_type! {
    #[il2cpp("", "DefaultEnvironmentEvents", feature = "DefaultEnvironmentEvents")]
    class DefaultEnvironmentEvents: __il::Il2CppObject {
        fields {
            pub _basicBeatmapEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_BasicBeatmapEvent>>>,
            pub _lightGroupEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupEvent>>>,
        }
        types {
            #[cfg(feature = "DefaultEnvironmentEvents+BasicBeatmapEvent")]
            pub BasicBeatmapEvent = crate::GlobalNamespace::DefaultEnvironmentEvents_BasicBeatmapEvent;
            #[cfg(feature = "DefaultEnvironmentEvents+LightGroupDistribution")]
            pub LightGroupDistribution = crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution;
            #[cfg(feature = "DefaultEnvironmentEvents+LightGroupEvent")]
            pub LightGroupEvent = crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupEvent;
            #[cfg(feature = "DefaultEnvironmentEvents+LightGroupFiltering")]
            pub LightGroupFiltering = crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupFiltering;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_basicBeatmapEvents() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_BasicBeatmapEvent>>>;
            inst fn get_isEmpty() -> bool;
            inst fn get_lightGroupEvents() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupEvent>>>;
        }
    }
}
#[cfg(feature = "cordl_class_DefaultEnvironmentEvents+BasicBeatmapEvent")]
cordl_type! {
    #[il2cpp("", "DefaultEnvironmentEvents/BasicBeatmapEvent", feature = "DefaultEnvironmentEvents+BasicBeatmapEvent")]
    class DefaultEnvironmentEvents_BasicBeatmapEvent: __il::Il2CppObject {
        fields {
            pub _eventType: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _value: i32,
            pub _floatValue: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_eventType() -> crate::GlobalNamespace::BasicBeatmapEventType;
            inst fn get_floatValue() -> f32;
            inst fn get_value() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_DefaultEnvironmentEvents+LightGroupDistribution")]
cordl_type! {
    #[il2cpp("", "DefaultEnvironmentEvents/LightGroupDistribution", feature = "DefaultEnvironmentEvents+LightGroupDistribution")]
    class DefaultEnvironmentEvents_LightGroupDistribution: __il::Il2CppObject {
        fields {
            pub _useDistribution: bool,
            pub _distributionParam: f32,
            pub _distributionParamType: crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_distributionParam() -> f32;
            inst fn get_distributionParamType() -> crate::GlobalNamespace::BeatmapEventDataBox_DistributionParamType;
            inst fn get_useDistribution() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_DefaultEnvironmentEvents+LightGroupEvent")]
cordl_type! {
    #[il2cpp("", "DefaultEnvironmentEvents/LightGroupEvent", feature = "DefaultEnvironmentEvents+LightGroupEvent")]
    class DefaultEnvironmentEvents_LightGroupEvent: __il::Il2CppObject {
        fields {
            pub _lightGroup: __il::Gc<crate::GlobalNamespace::LightGroupSO>,
            pub _environmentColorType: crate::GlobalNamespace::EnvironmentColorType,
            pub _brightness: f32,
            pub _brightnessDistribution: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>,
            pub _brightnessFiltering: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupFiltering>,
            pub _rotationX: f32,
            pub _rotationY: f32,
            pub _rotationZ: f32,
            pub _rotationXDistribution: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>,
            pub _rotationYDistribution: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>,
            pub _rotationZDistribution: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>,
            pub _rotationFiltering: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupFiltering>,
            pub _translationX: f32,
            pub _translationY: f32,
            pub _translationZ: f32,
            pub _translationXDistribution: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>,
            pub _translationYDistribution: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>,
            pub _translationZDistribution: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>,
            pub _translationFiltering: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupFiltering>,
            pub _floatFxValue: f32,
            pub _floatFxDistribution: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>,
            pub _floatFxFiltering: __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupFiltering>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_brightness() -> f32;
            inst fn get_brightnessDistribution() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>;
            inst fn get_brightnessFiltering() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupFiltering>;
            inst fn get_environmentColorType() -> crate::GlobalNamespace::EnvironmentColorType;
            inst fn get_floatFxDistribution() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>;
            inst fn get_floatFxFiltering() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupFiltering>;
            inst fn get_floatFxValue() -> f32;
            inst fn get_lightGroup() -> __il::Gc<crate::GlobalNamespace::LightGroupSO>;
            inst fn get_rotationFiltering() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupFiltering>;
            inst fn get_rotationX() -> f32;
            inst fn get_rotationXDistribution() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>;
            inst fn get_rotationY() -> f32;
            inst fn get_rotationYDistribution() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>;
            inst fn get_rotationZ() -> f32;
            inst fn get_rotationZDistribution() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>;
            inst fn get_translationFiltering() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupFiltering>;
            inst fn get_translationX() -> f32;
            inst fn get_translationXDistribution() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>;
            inst fn get_translationY() -> f32;
            inst fn get_translationYDistribution() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>;
            inst fn get_translationZ() -> f32;
            inst fn get_translationZDistribution() -> __il::Gc<crate::GlobalNamespace::DefaultEnvironmentEvents_LightGroupDistribution>;
        }
    }
}
#[cfg(feature = "cordl_class_DefaultEnvironmentEvents+LightGroupFiltering")]
cordl_type! {
    #[il2cpp("", "DefaultEnvironmentEvents/LightGroupFiltering", feature = "DefaultEnvironmentEvents+LightGroupFiltering")]
    class DefaultEnvironmentEvents_LightGroupFiltering: __il::Il2CppObject {
        fields {
            pub _useFiltering: bool,
            pub _randomType: crate::GlobalNamespace::IndexFilter_IndexFilterRandomType,
            pub _limit: f32,
            pub _alsoAffectType: crate::GlobalNamespace::IndexFilter_IndexFilterLimitAlsoAffectType,
            pub _seed: i32,
            pub _chunks: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_alsoAffectType() -> crate::GlobalNamespace::IndexFilter_IndexFilterLimitAlsoAffectType;
            inst fn get_chunks() -> i32;
            inst fn get_limit() -> f32;
            inst fn get_randomType() -> crate::GlobalNamespace::IndexFilter_IndexFilterRandomType;
            inst fn get_seed() -> i32;
            inst fn get_useFiltering() -> bool;
        }
    }
}
