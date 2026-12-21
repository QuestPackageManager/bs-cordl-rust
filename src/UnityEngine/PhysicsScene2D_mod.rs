use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PhysicsScene2D")]
cordl_type! {
    #[il2cpp("UnityEngine", "PhysicsScene2D", feature = "UnityEngine+PhysicsScene2D")]
    struct PhysicsScene2D {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::PhysicsScene2D>,
        }
        fields {
            pub m_Handle: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PhysicsScene2D1(other: crate::UnityEngine::PhysicsScene2D) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn GetRayIntersectionArray_Internal(physicsScene: crate::UnityEngine::PhysicsScene2D, origin: crate::UnityEngine::Vector3, direction: crate::UnityEngine::Vector3, distance: f32, layerMask: i32, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>) -> i32;
            static fn GetRayIntersectionArray_Internal_Injected(physicsScene: __il::ByRef<crate::UnityEngine::PhysicsScene2D>, origin: __il::ByRef<crate::UnityEngine::Vector3>, direction: __il::ByRef<crate::UnityEngine::Vector3>, distance: f32, layerMask: i32, results: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            inst fn GetRayIntersection_Il2CppArray_i32_1(ray: crate::UnityEngine::Ray, distance: f32, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>, layerMask: i32) -> i32 = "GetRayIntersection";
            static fn GetRayIntersection_Internal(physicsScene: crate::UnityEngine::PhysicsScene2D, origin: crate::UnityEngine::Vector3, direction: crate::UnityEngine::Vector3, distance: f32, layerMask: i32) -> crate::UnityEngine::RaycastHit2D;
            static fn GetRayIntersection_Internal_Injected(physicsScene: __il::ByRef<crate::UnityEngine::PhysicsScene2D>, origin: __il::ByRef<crate::UnityEngine::Vector3>, direction: __il::ByRef<crate::UnityEngine::Vector3>, distance: f32, layerMask: i32, ret: __il::ByRefMut<crate::UnityEngine::RaycastHit2D>);
            inst fn GetRayIntersection_i32_0(ray: crate::UnityEngine::Ray, distance: f32, layerMask: i32) -> crate::UnityEngine::RaycastHit2D = "GetRayIntersection";
            static fn RaycastArray_Internal(physicsScene: crate::UnityEngine::PhysicsScene2D, origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32, contactFilter: crate::UnityEngine::ContactFilter2D, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>) -> i32;
            static fn RaycastArray_Internal_Injected(physicsScene: __il::ByRef<crate::UnityEngine::PhysicsScene2D>, origin: __il::ByRef<crate::UnityEngine::Vector2>, direction: __il::ByRef<crate::UnityEngine::Vector2>, distance: f32, contactFilter: __il::ByRef<crate::UnityEngine::ContactFilter2D>, results: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> i32;
            static fn RaycastList_Internal(physicsScene: crate::UnityEngine::PhysicsScene2D, origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32, contactFilter: crate::UnityEngine::ContactFilter2D, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::RaycastHit2D>>) -> i32;
            static fn RaycastList_Internal_Injected(physicsScene: __il::ByRef<crate::UnityEngine::PhysicsScene2D>, origin: __il::ByRef<crate::UnityEngine::Vector2>, direction: __il::ByRef<crate::UnityEngine::Vector2>, distance: f32, contactFilter: __il::ByRef<crate::UnityEngine::ContactFilter2D>, results: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableListWrapper>) -> i32;
            inst fn Raycast_ContactFilter2D1(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32, contactFilter: crate::UnityEngine::ContactFilter2D) -> crate::UnityEngine::RaycastHit2D = "Raycast";
            inst fn Raycast_ContactFilter2D_Il2CppArray2(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32, contactFilter: crate::UnityEngine::ContactFilter2D, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>) -> i32 = "Raycast";
            inst fn Raycast_ContactFilter2D_List_1_3(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32, contactFilter: crate::UnityEngine::ContactFilter2D, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::RaycastHit2D>>) -> i32 = "Raycast";
            static fn Raycast_Internal(physicsScene: crate::UnityEngine::PhysicsScene2D, origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32, contactFilter: crate::UnityEngine::ContactFilter2D) -> crate::UnityEngine::RaycastHit2D;
            static fn Raycast_Internal_Injected(physicsScene: __il::ByRef<crate::UnityEngine::PhysicsScene2D>, origin: __il::ByRef<crate::UnityEngine::Vector2>, direction: __il::ByRef<crate::UnityEngine::Vector2>, distance: f32, contactFilter: __il::ByRef<crate::UnityEngine::ContactFilter2D>, ret: __il::ByRefMut<crate::UnityEngine::RaycastHit2D>);
            inst fn Raycast_i32_0(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32, layerMask: i32) -> crate::UnityEngine::RaycastHit2D = "Raycast";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
