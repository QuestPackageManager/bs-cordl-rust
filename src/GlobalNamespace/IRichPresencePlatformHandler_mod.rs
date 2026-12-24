use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IRichPresencePlatformHandler")]
cordl_type! {
    #[il2cpp("", "IRichPresencePlatformHandler", feature = "IRichPresencePlatformHandler")]
    interface IRichPresencePlatformHandler, contract = IRichPresencePlatformHandler_Methods {
        methods {
            virtual(1) fn Clear();
            virtual(0) fn SetPresence(richPresenceData: __il::Gc<crate::GlobalNamespace::IRichPresenceData>);
        }
    }
}
