use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Jobs+IJob")]
cordl_type! {
    #[il2cpp("Unity.Jobs", "IJob", feature = "Unity+Jobs+IJob")]
    interface IJob {
        methods {
            virtual(0) fn Execute();
        }
    }
}
