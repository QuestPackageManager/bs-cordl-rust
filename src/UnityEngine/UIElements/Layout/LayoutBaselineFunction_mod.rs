use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutBaselineFunction")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutBaselineFunction", feature = "UnityEngine+UIElements+Layout+LayoutBaselineFunction")]
    class LayoutBaselineFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(node: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutNode>, width: f32, height: f32) -> f32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
