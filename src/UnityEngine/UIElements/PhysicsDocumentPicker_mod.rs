use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PhysicsDocumentPicker")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PhysicsDocumentPicker", feature = "UnityEngine+UIElements+PhysicsDocumentPicker")]
    class PhysicsDocumentPicker: __il::Il2CppObject {
        methods {
            inst fn GetCapturingDocument(pointerId: i32, capturingDocument: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIDocument>>) -> bool;
            ctor fn New();
            inst fn Pick(worldRay: crate::UnityEngine::Ray, maxDistance: f32, layerMask: i32, collider: __il::ByRefMut<__il::Gc<crate::UnityEngine::Collider>>, document: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIDocument>>, pickedElement: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>, distance: __il::ByRefMut<f32>);
            inst fn TryPickWithCapture(pointerId: i32, worldRay: crate::UnityEngine::Ray, maxDistance: f32, layerMask: i32, collider: __il::ByRefMut<__il::Gc<crate::UnityEngine::Collider>>, document: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIDocument>>, elementUnderPointer: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>, distance: __il::ByRefMut<f32>, captured: __il::ByRefMut<bool>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
