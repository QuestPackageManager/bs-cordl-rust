use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobParallelForBatch")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForBatch", feature = "Unity+Jobs+IJobParallelForBatch")]
    interface IJobParallelForBatch {
        methods {
            virtual(0) fn Execute(startIndex: i32, count: i32);
        }
    }
}
