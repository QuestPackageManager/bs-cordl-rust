use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+InvokeMeasureFunctionDelegate")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "InvokeMeasureFunctionDelegate", feature = "UnityEngine+UIElements+Layout+InvokeMeasureFunctionDelegate")]
    class InvokeMeasureFunctionDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(node: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutNode>, width: f32, widthMode: crate::UnityEngine::UIElements::Layout::LayoutMeasureMode, height: f32, heightMode: crate::UnityEngine::UIElements::Layout::LayoutMeasureMode, exception: __il::ByRefMut<crate::System::IntPtr>, result: __il::ByRefMut<crate::UnityEngine::UIElements::Layout::LayoutSize>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
