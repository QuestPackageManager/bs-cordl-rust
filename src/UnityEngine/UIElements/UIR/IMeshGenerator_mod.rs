use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+IMeshGenerator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "IMeshGenerator", feature = "UnityEngine+UIElements+UIR+IMeshGenerator")]
    interface IMeshGenerator {
        methods {
            virtual(5) fn DrawBorder(borderParams: crate::UnityEngine::UIElements::UIR::MeshGenerator_BorderParams);
            virtual(3) fn DrawNativeText(textInfo: __il::ValueTypePadding<8>, pos: crate::UnityEngine::Vector2);
            virtual(4) fn DrawRectangle(rectParams: crate::UnityEngine::UIElements::UIR::MeshGenerator_RectangleParams);
            virtual(6) fn DrawRectangleRepeat(rectParams: crate::UnityEngine::UIElements::UIR::MeshGenerator_RectangleParams, totalRect: crate::UnityEngine::Rect, scaledPixelsPerPoint: f32);
            virtual(2) fn DrawText(vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>>, indices: __il::Gc<crate::System::Collections::Generic::List_1<crate::Unity::Collections::NativeSlice_1<u16>>>, materials: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Material>>>, renderModes: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::TextCore::LowLevel::GlyphRenderMode>>);
            virtual(7) fn ScheduleJobs(mgc: __il::Gc<__il::Il2CppObject>);
            virtual(1) fn get_textJobSystem() -> __il::Gc<crate::UnityEngine::UIElements::UITKTextJobSystem>;
            virtual(0) fn set_currentElement(value: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
        }
    }
}
