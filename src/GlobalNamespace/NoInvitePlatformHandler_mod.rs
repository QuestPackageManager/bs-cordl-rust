use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoInvitePlatformHandler")]
cordl_type! {
    #[il2cpp("", "NoInvitePlatformHandler", feature = "NoInvitePlatformHandler")]
    class NoInvitePlatformHandler: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IInvitePlatformHandler,
        }
        methods {
            ctor fn New();
            inst fn OpenInvitePanel();
            inst fn _ctor() = ".ctor";
            inst fn get_isSupported() -> bool;
        }
    }
}
