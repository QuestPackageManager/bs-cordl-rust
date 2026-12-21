use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+BestFitAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "BestFitAllocator", feature = "UnityEngine+UIElements+UIR+BestFitAllocator")]
    class BestFitAllocator: __il::Il2CppObject {
        fields {
            pub _totalSize_k__BackingField: u32,
            pub m_FirstBlock: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>,
            pub m_FirstAvailableBlock: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>,
            pub m_BlockPool: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_BlockPool>,
            pub m_HighWatermark: u32,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+BestFitAllocator+Block")]
            pub Block = crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block;
            #[cfg(feature = "UnityEngine+UIElements+UIR+BestFitAllocator+BlockPool")]
            pub BlockPool = crate::UnityEngine::UIElements::UIR::BestFitAllocator_BlockPool;
        }
        methods {
            inst fn Allocate(_cordl_size: u32) -> crate::UnityEngine::UIElements::UIR::Alloc;
            inst fn BestFitFindAvailableBlock(_cordl_size: u32) -> __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>;
            inst fn CoalesceBlockWithPrevious(block: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>) -> __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>;
            inst fn Free(alloc: crate::UnityEngine::UIElements::UIR::Alloc);
            ctor fn New(_cordl_size: u32);
            inst fn SplitBlock(block: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>, _cordl_size: u32);
            inst fn _ctor(_cordl_size: u32) = ".ctor";
            inst fn get_highWatermark() -> u32;
            inst fn get_totalSize() -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+BestFitAllocator+Block")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "BestFitAllocator/Block", feature = "UnityEngine+UIElements+UIR+BestFitAllocator+Block")]
    class BestFitAllocator_Block: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>> {
        fields {
            pub start: u32,
            pub end: u32,
            pub prev: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>,
            pub next: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>,
            pub prevAvailable: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>,
            pub nextAvailable: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>,
            pub allocated: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_size() -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+BestFitAllocator+BlockPool")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "BestFitAllocator/BlockPool", feature = "UnityEngine+UIElements+UIR+BestFitAllocator+BlockPool")]
    class BestFitAllocator_BlockPool: crate::UnityEngine::UIElements::UIR::LinkedPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>> {
        methods {
            static fn CreateBlock() -> __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>;
            ctor fn New();
            static fn ResetBlock(block: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator_Block>);
            inst fn _ctor() = ".ctor";
        }
    }
}
