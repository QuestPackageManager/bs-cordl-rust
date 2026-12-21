use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutMeasureFunction")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutMeasureFunction", feature = "UnityEngine+UIElements+Layout+LayoutMeasureFunction")]
    class LayoutMeasureFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, node: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutNode>, width: f32, widthMode: crate::UnityEngine::UIElements::Layout::LayoutMeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::Layout::LayoutMeasureMode, result: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutSize>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
