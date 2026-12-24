use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobParallelForFilter")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForFilter", feature = "Unity+Jobs+IJobParallelForFilter")]
    interface IJobParallelForFilter, contract = IJobParallelForFilter_Methods {
        methods {
            virtual(0) fn Execute(index: i32) -> bool;
        }
    }
}
