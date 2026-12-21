use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ProfilerMetrics")]
cordl_type! {
    #[il2cpp("", "ProfilerMetrics", feature = "ProfilerMetrics")]
    class ProfilerMetrics: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _metrics: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::ProfilerMetrics_ProfilerMetric>>,
            pub _profilerRecorders: __il::Gc<__il::Il2CppArray<crate::Unity::Profiling::ProfilerRecorder>>,
            pub _samples: __il::Gc<crate::System::Collections::Generic::List_1<i64>>,
        }
        consts {
            kExposedMetricsCap: i32 = 256i32;
        }
        types {
            #[cfg(feature = "ProfilerMetrics+ProfilerMetric")]
            pub ProfilerMetric = crate::GlobalNamespace::ProfilerMetrics_ProfilerMetric;
        }
        methods {
            static fn AddExposedMetrics(list: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::ProfilerMetrics_ProfilerMetric>>);
            inst fn CaptureFrame();
            inst fn Dispose();
            inst fn GenerateListReport(units: bool) -> __il::Gc<__il::Il2CppString>;
            inst fn GenerateTableReport(units: bool) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(metrics: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::ProfilerMetrics_ProfilerMetric>>, profilerRecorders: __il::Gc<__il::Il2CppArray<crate::Unity::Profiling::ProfilerRecorder>>, initialFrameCapacity: i32);
            static fn Record(metrics: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::ProfilerMetrics_ProfilerMetric>>, initialFrameCapacity: i32) -> __il::Gc<crate::GlobalNamespace::ProfilerMetrics>;
            static fn RecordAllMetrics(initialFrameCapacity: i32, listed: bool) -> __il::Gc<crate::GlobalNamespace::ProfilerMetrics>;
            static fn RecordFrameTimingMetrics(initialFrameCapacity: i32) -> __il::Gc<crate::GlobalNamespace::ProfilerMetrics>;
            static fn RecordListedMetrics(initialFrameCapacity: i32) -> __il::Gc<crate::GlobalNamespace::ProfilerMetrics>;
            static fn RecordMemoryMetrics(initialFrameCapacity: i32) -> __il::Gc<crate::GlobalNamespace::ProfilerMetrics>;
            static fn RecordRenderingMetrics(initialFrameCapacity: i32) -> __il::Gc<crate::GlobalNamespace::ProfilerMetrics>;
            inst fn _ctor(metrics: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::ProfilerMetrics_ProfilerMetric>>, profilerRecorders: __il::Gc<__il::Il2CppArray<crate::Unity::Profiling::ProfilerRecorder>>, initialFrameCapacity: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ProfilerMetrics+ProfilerMetric")]
cordl_type! {
    #[il2cpp("", "ProfilerMetrics/ProfilerMetric", feature = "ProfilerMetrics+ProfilerMetric")]
    struct ProfilerMetrics_ProfilerMetric {
        fields {
            pub category: crate::Unity::Profiling::ProfilerCategory,
            pub name: __il::Gc<__il::Il2CppString>,
        }
    }
}
