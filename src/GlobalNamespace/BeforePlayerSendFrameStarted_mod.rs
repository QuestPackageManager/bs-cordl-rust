use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeforePlayerSendFrameStarted")]
cordl_type! {
    #[il2cpp("", "BeforePlayerSendFrameStarted", feature = "BeforePlayerSendFrameStarted")]
    class BeforePlayerSendFrameStarted: crate::GlobalNamespace::UnityPlayerLoopMarker_1<__il::Gc<crate::GlobalNamespace::BeforePlayerSendFrameStarted>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
