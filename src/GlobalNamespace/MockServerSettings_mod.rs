use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockServerSettings")]
cordl_type! {
    #[il2cpp("", "MockServerSettings", feature = "MockServerSettings")]
    class MockServerSettings: crate::GlobalNamespace::MockPlayerSettings {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
