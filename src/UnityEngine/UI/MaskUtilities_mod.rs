use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+MaskUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "MaskUtilities", feature = "UnityEngine+UI+MaskUtilities")]
    class MaskUtilities: __il::Il2CppObject {
        methods {
            static fn FindRootSortOverrideCanvas(start: __il::Gc<crate::UnityEngine::Transform>) -> __il::Gc<crate::UnityEngine::Transform>;
            static fn GetRectMaskForClippable(clippable: __il::Gc<crate::UnityEngine::UI::IClippable>) -> __il::Gc<crate::UnityEngine::UI::RectMask2D>;
            static fn GetRectMasksForClip(clipper: __il::Gc<crate::UnityEngine::UI::RectMask2D>, masks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::RectMask2D>>>);
            static fn GetStencilDepth(transform: __il::Gc<crate::UnityEngine::Transform>, stopAfter: __il::Gc<crate::UnityEngine::Transform>) -> i32;
            static fn IsDescendantOrSelf(father: __il::Gc<crate::UnityEngine::Transform>, child: __il::Gc<crate::UnityEngine::Transform>) -> bool;
            ctor fn New();
            static fn Notify2DMaskStateChanged(mask: __il::Gc<crate::UnityEngine::Component>);
            static fn NotifyStencilStateChanged(mask: __il::Gc<crate::UnityEngine::Component>);
            inst fn _ctor() = ".ctor";
        }
    }
}
