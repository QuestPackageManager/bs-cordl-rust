use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+ProfilerRecorderSample")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "ProfilerRecorderSample", feature = "Unity+Profiling+ProfilerRecorderSample")]
    struct ProfilerRecorderSample {
        fields {
            pub value: i64,
            pub count: i64,
            pub refValue: i64,
        }
        methods {
            inst fn get_Count() -> i64;
            inst fn get_Value() -> i64;
        }
    }
}
