use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IInvitePlatformHandler")]
cordl_type! {
    #[il2cpp("", "IInvitePlatformHandler", feature = "IInvitePlatformHandler")]
    interface IInvitePlatformHandler, contract = IInvitePlatformHandler_Methods {
        methods {
            virtual(1) fn OpenInvitePanel();
            virtual(0) fn get_isSupported() -> bool;
        }
    }
}
