use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalMissingHandlerResponses")]
cordl_type! {
    #[il2cpp("Zenject", "SignalMissingHandlerResponses")]
    enum SignalMissingHandlerResponses: i32 {
        Ignore = 0i32,
        Throw = 1i32,
        Warn = 2i32,
    }
}
