use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Physics2D")]
cordl_type! {
    #[il2cpp("UnityEngine", "Physics2D", feature = "UnityEngine+Physics2D")]
    class Physics2D: __il::Il2CppObject {
        methods {
            static fn GetRayIntersection(ray: crate::UnityEngine::Ray, distance: f32, layerMask: i32) -> crate::UnityEngine::RaycastHit2D;
            static fn GetRayIntersectionAll_Internal(physicsScene: crate::UnityEngine::PhysicsScene2D, origin: crate::UnityEngine::Vector3, direction: crate::UnityEngine::Vector3, distance: f32, layerMask: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>;
            static fn GetRayIntersectionAll_Internal_Injected(physicsScene: __il::ByRef<crate::UnityEngine::PhysicsScene2D>, origin: __il::ByRef<crate::UnityEngine::Vector3>, direction: __il::ByRef<crate::UnityEngine::Vector3>, distance: f32, layerMask: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            static fn GetRayIntersectionAll_Ray0(ray: crate::UnityEngine::Ray) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>> = "GetRayIntersectionAll";
            static fn GetRayIntersectionAll_f32_1(ray: crate::UnityEngine::Ray, distance: f32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>> = "GetRayIntersectionAll";
            static fn GetRayIntersectionAll_f32_i32_2(ray: crate::UnityEngine::Ray, distance: f32, layerMask: i32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>> = "GetRayIntersectionAll";
            static fn GetRayIntersectionNonAlloc_Ray_Il2CppArray1(ray: crate::UnityEngine::Ray, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>) -> i32 = "GetRayIntersectionNonAlloc";
            static fn GetRayIntersectionNonAlloc_f32_2(ray: crate::UnityEngine::Ray, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>, distance: f32) -> i32 = "GetRayIntersectionNonAlloc";
            static fn GetRayIntersectionNonAlloc_f32_i32_0(ray: crate::UnityEngine::Ray, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>, distance: f32, layerMask: i32) -> i32 = "GetRayIntersectionNonAlloc";
            static fn Raycast_ContactFilter2D_Il2CppArray5(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, contactFilter: crate::UnityEngine::ContactFilter2D, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>) -> i32 = "Raycast";
            static fn Raycast_ContactFilter2D_Il2CppArray_f32_6(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, contactFilter: crate::UnityEngine::ContactFilter2D, results: __il::Gc<__il::Il2CppArray<crate::UnityEngine::RaycastHit2D>>, distance: f32) -> i32 = "Raycast";
            static fn Raycast_ContactFilter2D_List_1_f32_7(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, contactFilter: crate::UnityEngine::ContactFilter2D, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::RaycastHit2D>>, distance: f32) -> i32 = "Raycast";
            static fn Raycast_Vector2_Vector2_0(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2) -> crate::UnityEngine::RaycastHit2D = "Raycast";
            static fn Raycast_f32_1(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32) -> crate::UnityEngine::RaycastHit2D = "Raycast";
            static fn Raycast_f32_i32_2(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32, layerMask: i32) -> crate::UnityEngine::RaycastHit2D = "Raycast";
            static fn Raycast_f32_i32_f32_3(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32, layerMask: i32, minDepth: f32) -> crate::UnityEngine::RaycastHit2D = "Raycast";
            static fn Raycast_f32_i32_f32_f32_4(origin: crate::UnityEngine::Vector2, direction: crate::UnityEngine::Vector2, distance: f32, layerMask: i32, minDepth: f32, maxDepth: f32) -> crate::UnityEngine::RaycastHit2D = "Raycast";
            static fn get_defaultPhysicsScene() -> crate::UnityEngine::PhysicsScene2D;
            static fn get_queriesHitTriggers() -> bool;
        }
    }
}
