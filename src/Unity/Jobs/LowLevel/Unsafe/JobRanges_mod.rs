use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+LowLevel+Unsafe+JobRanges")]
cordl_type! {
    #[il2cpp("Unity.Jobs.LowLevel.Unsafe", "JobRanges", feature = "Unity+Jobs+LowLevel+Unsafe+JobRanges")]
    struct JobRanges {
        fields {
            pub BatchSize: i32,
            pub NumJobs: i32,
            pub TotalIterationCount: i32,
            pub StartEndIndex: crate::System::IntPtr,
        }
    }
}
