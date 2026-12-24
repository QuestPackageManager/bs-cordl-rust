use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobFilter")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobFilter", feature = "Unity+Jobs+IJobFilter")]
    interface IJobFilter, contract = IJobFilter_Methods {
        methods {
            virtual(0) fn Execute(index: i32) -> bool;
        }
    }
}
