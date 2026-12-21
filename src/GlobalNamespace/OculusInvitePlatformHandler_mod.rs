use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusInvitePlatformHandler")]
cordl_type! {
    #[il2cpp("", "OculusInvitePlatformHandler", feature = "OculusInvitePlatformHandler")]
    class OculusInvitePlatformHandler: __il::Il2CppObject {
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
