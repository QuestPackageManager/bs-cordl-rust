use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TestInvitePlatformHandler")]
cordl_type! {
    #[il2cpp("", "TestInvitePlatformHandler", feature = "TestInvitePlatformHandler")]
    class TestInvitePlatformHandler: __il::Il2CppObject {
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
