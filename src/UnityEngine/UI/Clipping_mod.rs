use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+Clipping")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "Clipping", feature = "UnityEngine+UI+Clipping")]
    class Clipping: __il::Il2CppObject {
        methods {
            static fn FindCullAndClipWorldRect(rectMaskParents: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UI::RectMask2D>>>, validRect: __il::ByRefMut<bool>) -> crate::UnityEngine::Rect;
        }
    }
}
