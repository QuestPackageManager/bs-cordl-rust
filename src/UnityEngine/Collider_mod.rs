use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Collider")]
cordl_type! {
    #[il2cpp("UnityEngine", "Collider", feature = "UnityEngine+Collider")]
    class Collider: crate::UnityEngine::Component {
        methods {
            inst fn ClosestPoint(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            inst fn ClosestPointOnBounds(position: crate::UnityEngine::Vector3) -> crate::UnityEngine::Vector3;
            static fn ClosestPoint_Injected(_unity_self: crate::System::IntPtr, position: __il::ByRef<crate::UnityEngine::Vector3>, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn GetGeometry<T>() -> T;
            inst fn Internal_ClosestPointOnBounds(point: crate::UnityEngine::Vector3, outPos: __il::ByRefMut<crate::UnityEngine::Vector3>, distance: __il::ByRefMut<f32>);
            static fn Internal_ClosestPointOnBounds_Injected(_unity_self: crate::System::IntPtr, point: __il::ByRef<crate::UnityEngine::Vector3>, outPos: __il::ByRefMut<crate::UnityEngine::Vector3>, distance: __il::ByRefMut<f32>);
            ctor fn New();
            inst fn Raycast_ByRefMut_f32_1(ray: crate::UnityEngine::Ray, hitInfo: __il::ByRefMut<crate::UnityEngine::RaycastHit>, maxDistance: f32) -> bool = "Raycast";
            static fn Raycast_Injected(_unity_self: crate::System::IntPtr, ray: __il::ByRef<crate::UnityEngine::Ray>, maxDistance: f32, hasHit: __il::ByRefMut<bool>, ret: __il::ByRefMut<crate::UnityEngine::RaycastHit>);
            inst fn Raycast_f32_ByRefMut0(ray: crate::UnityEngine::Ray, maxDistance: f32, hasHit: __il::ByRefMut<bool>) -> crate::UnityEngine::RaycastHit = "Raycast";
            inst fn _ctor() = ".ctor";
            inst fn get_GeometryHolder() -> crate::UnityEngine::LowLevelPhysics::GeometryHolder;
            static fn get_GeometryHolder_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::LowLevelPhysics::GeometryHolder>);
            inst fn get_attachedArticulationBody() -> __il::Gc<crate::UnityEngine::ArticulationBody>;
            static fn get_attachedArticulationBody_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_attachedRigidbody() -> __il::Gc<crate::UnityEngine::Rigidbody>;
            static fn get_attachedRigidbody_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_bounds() -> crate::UnityEngine::Bounds;
            static fn get_bounds_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bounds>);
            inst fn get_contactOffset() -> f32;
            static fn get_contactOffset_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_enabled() -> bool;
            static fn get_enabled_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_excludeLayers() -> crate::UnityEngine::LayerMask;
            static fn get_excludeLayers_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::LayerMask>);
            inst fn get_hasModifiableContacts() -> bool;
            static fn get_hasModifiableContacts_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_includeLayers() -> crate::UnityEngine::LayerMask;
            static fn get_includeLayers_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::LayerMask>);
            inst fn get_isTrigger() -> bool;
            static fn get_isTrigger_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_layerOverridePriority() -> i32;
            static fn get_layerOverridePriority_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_material() -> __il::Gc<crate::UnityEngine::PhysicsMaterial>;
            static fn get_material_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_providesContacts() -> bool;
            static fn get_providesContacts_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_sharedMaterial() -> __il::Gc<crate::UnityEngine::PhysicsMaterial>;
            static fn get_sharedMaterial_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn set_contactOffset(value: f32);
            static fn set_contactOffset_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_enabled(value: bool);
            static fn set_enabled_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_excludeLayers(value: crate::UnityEngine::LayerMask);
            static fn set_excludeLayers_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::LayerMask>);
            inst fn set_hasModifiableContacts(value: bool);
            static fn set_hasModifiableContacts_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_includeLayers(value: crate::UnityEngine::LayerMask);
            static fn set_includeLayers_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::LayerMask>);
            inst fn set_isTrigger(value: bool);
            static fn set_isTrigger_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_layerOverridePriority(value: i32);
            static fn set_layerOverridePriority_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_material(value: __il::Gc<crate::UnityEngine::PhysicsMaterial>);
            static fn set_material_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_providesContacts(value: bool);
            static fn set_providesContacts_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_sharedMaterial(value: __il::Gc<crate::UnityEngine::PhysicsMaterial>);
            static fn set_sharedMaterial_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
        }
    }
}
