use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+DepthOrderedDirtyTracking")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "DepthOrderedDirtyTracking", feature = "UnityEngine+UIElements+UIR+DepthOrderedDirtyTracking")]
    struct DepthOrderedDirtyTracking {
        fields {
            pub owner: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>,
            pub heads: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>>>,
            pub tails: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>>>,
            pub minDepths: __il::Gc<__il::Il2CppArray<i32>>,
            pub maxDepths: __il::Gc<__il::Il2CppArray<i32>>,
            pub dirtyID: u32,
        }
        methods {
            inst fn ClearDirty(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyTypesInverse: crate::UnityEngine::UIElements::UIR::RenderDataDirtyTypes);
            inst fn EnsureFits(maxDepth: i32);
            inst fn RegisterDirty(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyTypes: crate::UnityEngine::UIElements::UIR::RenderDataDirtyTypes, dirtyTypeClass: crate::UnityEngine::UIElements::UIR::RenderDataDirtyTypeClasses);
            inst fn Reset();
        }
    }
}
