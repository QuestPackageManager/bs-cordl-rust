use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UtcTimeProvider")]
cordl_type! {
    #[il2cpp("", "UtcTimeProvider", feature = "UtcTimeProvider")]
    class UtcTimeProvider: __il::Il2CppObject {
        implements {
            crate::BGNet::Core::ITimeProvider,
        }
        methods {
            inst fn GetTicks() -> i64;
            inst fn GetTimeMs() -> i64;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
