use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IPollable")]
cordl_type! {
    #[il2cpp("", "IPollable", feature = "IPollable")]
    interface IPollable {
        methods {
            virtual(0) fn PollUpdate();
        }
    }
}
