use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerformanceConfigurationStats")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationStats", feature = "PerformanceConfigurationStats")]
    class PerformanceConfigurationStats: __il::Il2CppObject {
        fields {
            pub processorFrequency: crate::GlobalNamespace::PerformanceConfigurationStats_IntStats,
            pub batteryStatus: crate::GlobalNamespace::PerformanceConfigurationStats_EnumStats_1<crate::UnityEngine::BatteryStatus>,
            pub batteryLevel: crate::GlobalNamespace::PerformanceConfigurationStats_FloatStats,
            pub internetReachability: crate::GlobalNamespace::PerformanceConfigurationStats_EnumStats_1<crate::UnityEngine::NetworkReachability>,
            pub gpuUtilLevel: crate::GlobalNamespace::PerformanceConfigurationStats_FloatStats,
            pub powerSaving: crate::GlobalNamespace::PerformanceConfigurationStats_BoolStats,
            pub boundaryVisible: crate::GlobalNamespace::PerformanceConfigurationStats_BoolStats,
        }
        types {
            #[cfg(feature = "PerformanceConfigurationStats+BoolStats")]
            pub BoolStats = crate::GlobalNamespace::PerformanceConfigurationStats_BoolStats;
            #[cfg(feature = "PerformanceConfigurationStats+EnumStats_1")]
            pub EnumStats_1<T> = crate::GlobalNamespace::PerformanceConfigurationStats_EnumStats_1<T>;
            #[cfg(feature = "PerformanceConfigurationStats+FloatStats")]
            pub FloatStats = crate::GlobalNamespace::PerformanceConfigurationStats_FloatStats;
            #[cfg(feature = "PerformanceConfigurationStats+IntStats")]
            pub IntStats = crate::GlobalNamespace::PerformanceConfigurationStats_IntStats;
        }
        methods {
            static fn ConvertEnumToFlag<T>(value: T) -> i32;
            static fn ConvertFlagsToString<T>(flags: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceConfigurationStats+BoolStats")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationStats/BoolStats", feature = "PerformanceConfigurationStats+BoolStats")]
    struct PerformanceConfigurationStats_BoolStats {
        fields {
            pub off: i32,
            pub on: i32,
        }
        methods {
            inst fn CreateLogValue() -> __il::Gc<__il::Il2CppString>;
            inst fn Update(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceConfigurationStats+EnumStats_1")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationStats/EnumStats`1", feature = "PerformanceConfigurationStats+EnumStats_1")]
    struct PerformanceConfigurationStats_EnumStats_1<T> {
        fields {
            pub flags: i32,
        }
        methods {
            inst fn CreateLogValue() -> __il::Gc<__il::Il2CppString>;
            inst fn Update(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceConfigurationStats+FloatStats")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationStats/FloatStats", feature = "PerformanceConfigurationStats+FloatStats")]
    struct PerformanceConfigurationStats_FloatStats {
        fields {
            pub min: f32,
            pub max: f32,
        }
        methods {
            inst fn CreateLogValue() -> __il::Gc<__il::Il2CppString>;
            inst fn Update(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceConfigurationStats+IntStats")]
cordl_type! {
    #[il2cpp("", "PerformanceConfigurationStats/IntStats", feature = "PerformanceConfigurationStats+IntStats")]
    struct PerformanceConfigurationStats_IntStats {
        fields {
            pub min: i32,
            pub max: i32,
        }
        methods {
            inst fn CreateLogValue() -> __il::Gc<__il::Il2CppString>;
            inst fn Update(value: i32);
        }
    }
}
