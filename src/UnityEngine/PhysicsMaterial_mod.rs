use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PhysicsMaterial")]
cordl_type! {
    #[il2cpp("UnityEngine", "PhysicsMaterial", feature = "UnityEngine+PhysicsMaterial")]
    class PhysicsMaterial: crate::UnityEngine::Object, marker = UnityObject {
        methods {
            static fn Internal_CreateDynamicsMaterial(mat: __il::Gc<crate::UnityEngine::PhysicsMaterial>, name: __il::Gc<__il::Il2CppString>);
            static fn Internal_CreateDynamicsMaterial_Injected(mat: __il::Gc<crate::UnityEngine::PhysicsMaterial>, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_bounceCombine() -> crate::UnityEngine::PhysicsMaterialCombine;
            static fn get_bounceCombine_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::PhysicsMaterialCombine;
            inst fn get_bounciness() -> f32;
            static fn get_bounciness_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_dynamicFriction() -> f32;
            static fn get_dynamicFriction_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_frictionCombine() -> crate::UnityEngine::PhysicsMaterialCombine;
            static fn get_frictionCombine_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::PhysicsMaterialCombine;
            inst fn get_staticFriction() -> f32;
            static fn get_staticFriction_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn set_bounceCombine(value: crate::UnityEngine::PhysicsMaterialCombine);
            static fn set_bounceCombine_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::PhysicsMaterialCombine);
            inst fn set_bounciness(value: f32);
            static fn set_bounciness_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_dynamicFriction(value: f32);
            static fn set_dynamicFriction_Injected(_unity_self: crate::System::IntPtr, value: f32);
            inst fn set_frictionCombine(value: crate::UnityEngine::PhysicsMaterialCombine);
            static fn set_frictionCombine_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::PhysicsMaterialCombine);
            inst fn set_staticFriction(value: f32);
            static fn set_staticFriction_Injected(_unity_self: crate::System::IntPtr, value: f32);
        }
    }
}
