use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobParallelForDefer")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelForDefer", feature = "Unity+Jobs+IJobParallelForDefer")]
    interface IJobParallelForDefer, contract = IJobParallelForDefer_Methods {
        methods {
            virtual(0) fn Execute(index: i32);
        }
    }
}
