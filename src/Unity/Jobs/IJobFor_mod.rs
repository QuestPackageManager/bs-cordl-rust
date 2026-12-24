use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJobFor")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJobFor", feature = "Unity+Jobs+IJobFor")]
    interface IJobFor, contract = IJobFor_Methods {
        methods {
            virtual(0) fn Execute(index: i32);
        }
    }
}
