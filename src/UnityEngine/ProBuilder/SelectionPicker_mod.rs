use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+SelectionPicker")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SelectionPicker", feature = "UnityEngine+ProBuilder+SelectionPicker")]
    class SelectionPicker: __il::Il2CppObject {
        methods {
            static fn PickEdgesInRect(cam: __il::Gc<crate::UnityEngine::Camera>, rect: crate::UnityEngine::Rect, selectable: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, options: crate::UnityEngine::ProBuilder::PickerOptions, pixelsPerPoint: f32) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::UnityEngine::ProBuilder::Edge>>>>;
            static fn PickFace(camera: __il::Gc<crate::UnityEngine::Camera>, mousePosition: crate::UnityEngine::Vector3, pickable: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>) -> __il::Gc<crate::UnityEngine::ProBuilder::Face>;
            static fn PickFacesInRect(cam: __il::Gc<crate::UnityEngine::Camera>, rect: crate::UnityEngine::Rect, selectable: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, options: crate::UnityEngine::ProBuilder::PickerOptions, pixelsPerPoint: f32) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>>>;
            static fn PickVerticesInRect(cam: __il::Gc<crate::UnityEngine::Camera>, rect: crate::UnityEngine::Rect, selectable: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>>>, options: crate::UnityEngine::ProBuilder::PickerOptions, pixelsPerPoint: f32) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>, __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>>>;
        }
    }
}
