use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerformanceReport")]
cordl_type! {
    #[il2cpp("", "PerformanceReport", feature = "PerformanceReport")]
    class PerformanceReport: __il::Il2CppObject {
        types {
            #[cfg(feature = "PerformanceReport+FloatMetrics")]
            pub FloatMetrics = crate::GlobalNamespace::PerformanceReport_FloatMetrics;
            #[cfg(feature = "PerformanceReport+LongMetrics")]
            pub LongMetrics = crate::GlobalNamespace::PerformanceReport_LongMetrics;
            #[cfg(feature = "PerformanceReport+Metrics")]
            pub Metrics = crate::GlobalNamespace::PerformanceReport_Metrics;
            #[cfg(feature = "PerformanceReport+Metrics_1")]
            pub Metrics_1<T> = crate::GlobalNamespace::PerformanceReport_Metrics_1<T>;
        }
        methods {
            static fn CreateReportDescriptor_GameplayCoreSceneSetupData0(tag: __il::Gc<__il::Il2CppString>, sceneSetupData: __il::Gc<crate::GlobalNamespace::GameplayCoreSceneSetupData>) -> __il::Gc<__il::Il2CppString> = "CreateReportDescriptor";
            static fn CreateReportDescriptor_Il2CppString_Il2CppString_Il2CppString_Il2CppString1(tag: __il::Gc<__il::Il2CppString>, environmentName: __il::Gc<__il::Il2CppString>, levelId: __il::Gc<__il::Il2CppString>, difficulty: __il::Gc<__il::Il2CppString>, characteristic: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "CreateReportDescriptor";
            static fn CreateTimestamp(timestamp: crate::System::DateTime) -> __il::Gc<__il::Il2CppString>;
            static fn ListCvars(includeHeader: bool) -> __il::Gc<__il::Il2CppString>;
            static fn ListMetrics(includeHeader: bool, metrics: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::PerformanceReport_Metrics>>>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceReport+FloatMetrics")]
cordl_type! {
    #[il2cpp("", "PerformanceReport/FloatMetrics", feature = "PerformanceReport+FloatMetrics")]
    class PerformanceReport_FloatMetrics: crate::GlobalNamespace::PerformanceReport_Metrics_1<f32> {
        methods {
            virtual(4) fn GetValue(index: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceReport+LongMetrics")]
cordl_type! {
    #[il2cpp("", "PerformanceReport/LongMetrics", feature = "PerformanceReport+LongMetrics")]
    class PerformanceReport_LongMetrics: crate::GlobalNamespace::PerformanceReport_Metrics_1<i64> {
        methods {
            virtual(4) fn GetValue(index: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceReport+Metrics")]
cordl_type! {
    #[il2cpp("", "PerformanceReport/Metrics", feature = "PerformanceReport+Metrics")]
    class PerformanceReport_Metrics: __il::Il2CppObject, contract = PerformanceReport_Metrics_Methods {
        fields {
            pub Name: __il::Gc<__il::Il2CppString>,
        }
        methods {
            abstract(4) fn GetValue(index: i32) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            abstract(5) fn get_Count() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_PerformanceReport+Metrics_1")]
cordl_type! {
    #[il2cpp("", "PerformanceReport/Metrics`1", feature = "PerformanceReport+Metrics_1")]
    class PerformanceReport_Metrics_1<T>: crate::GlobalNamespace::PerformanceReport_Metrics, contract = PerformanceReport_Metrics_1_Methods {
        fields {
            pub Values: __il::Gc<__il::Il2CppArray<T>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_Count() -> i32;
        }
    }
}
