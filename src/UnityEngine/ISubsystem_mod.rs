use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ISubsystem")]
cordl_type! {
    #[il2cpp("UnityEngine", "ISubsystem", feature = "UnityEngine+ISubsystem")]
    interface ISubsystem {
        methods {
            virtual(2) fn Destroy();
            virtual(0) fn Start();
            virtual(1) fn Stop();
        }
    }
}
