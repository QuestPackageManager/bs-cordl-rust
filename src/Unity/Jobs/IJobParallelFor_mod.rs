use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobParallelFor")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobParallelFor", feature = "Unity+Jobs+IJobParallelFor")]
    interface IJobParallelFor, contract = IJobParallelFor_Methods {
        methods {
            virtual(0) fn Execute(index: i32);
        }
    }
}
