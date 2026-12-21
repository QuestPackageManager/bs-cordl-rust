use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Profiling+IgnoredByDeepProfilerAttribute")]
cordl_type! {
    #[il2cpp("Unity.Profiling", "IgnoredByDeepProfilerAttribute", feature = "Unity+Profiling+IgnoredByDeepProfilerAttribute")]
    class IgnoredByDeepProfilerAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
