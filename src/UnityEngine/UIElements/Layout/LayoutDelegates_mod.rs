use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutDelegates")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutDelegates", feature = "UnityEngine+UIElements+Layout+LayoutDelegates")]
    class LayoutDelegates: __il::Il2CppObject {
        methods {
            static fn InvokeBaselineFunction(node: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutNode>, width: f32, height: f32) -> f32;
            static fn InvokeMeasureFunction(node: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutNode>, width: f32, widthMode: crate::UnityEngine::UIElements::Layout::LayoutMeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::Layout::LayoutMeasureMode, exception: __il::ByRefMut<crate::System::IntPtr>, result: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutSize>);
        }
    }
}
