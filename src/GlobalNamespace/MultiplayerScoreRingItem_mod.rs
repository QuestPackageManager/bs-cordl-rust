use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerScoreRingItem")]
cordl_type! {
    #[il2cpp("", "MultiplayerScoreRingItem", feature = "MultiplayerScoreRingItem")]
    class MultiplayerScoreRingItem: crate::GlobalNamespace::MultiplayerScoreItem, marker = UnityObject {
        types {
            #[cfg(feature = "MultiplayerScoreRingItem+Pool")]
            pub Pool = crate::GlobalNamespace::MultiplayerScoreRingItem_Pool;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MultiplayerScoreRingItem+Pool")]
cordl_type! {
    #[il2cpp("", "MultiplayerScoreRingItem/Pool", feature = "MultiplayerScoreRingItem+Pool")]
    class MultiplayerScoreRingItem_Pool: crate::Zenject::MonoMemoryPool_1<__il::Gc<crate::GlobalNamespace::MultiplayerScoreRingItem>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
