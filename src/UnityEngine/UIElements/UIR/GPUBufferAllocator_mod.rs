use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+GPUBufferAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "GPUBufferAllocator", feature = "UnityEngine+UIElements+UIR+GPUBufferAllocator")]
    class GPUBufferAllocator: __il::Il2CppObject {
        fields {
            pub m_Low: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator>,
            pub m_High: __il::Gc<crate::UnityEngine::UIElements::UIR::BestFitAllocator>,
        }
        methods {
            inst fn Allocate(_cordl_size: u32, shortLived: bool) -> crate::UnityEngine::UIElements::UIR::Alloc;
            inst fn Free(alloc: crate::UnityEngine::UIElements::UIR::Alloc);
            inst fn HighLowCollide() -> bool;
            ctor fn New(maxSize: u32);
            inst fn _ctor(maxSize: u32) = ".ctor";
            inst fn get_isEmpty() -> bool;
        }
    }
}
