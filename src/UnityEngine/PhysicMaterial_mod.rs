use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+PhysicMaterial")]
cordl_type! {
    #[il2cpp("UnityEngine", "PhysicMaterial", feature = "UnityEngine+PhysicMaterial")]
    class PhysicMaterial: crate::UnityEngine::Object {
        fields {
            pub _bounciness_k__BackingField: f32,
            pub _dynamicFriction_k__BackingField: f32,
            pub _staticFriction_k__BackingField: f32,
            pub _frictionCombine_k__BackingField: crate::UnityEngine::PhysicMaterialCombine,
            pub _bounceCombine_k__BackingField: crate::UnityEngine::PhysicMaterialCombine,
            pub _bouncyness_k__BackingField: f32,
            pub _frictionDirection2_k__BackingField: crate::UnityEngine::Vector3,
            pub _dynamicFriction2_k__BackingField: f32,
            pub _staticFriction2_k__BackingField: f32,
            pub _frictionDirection_k__BackingField: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_bounceCombine() -> crate::UnityEngine::PhysicMaterialCombine;
            inst fn get_bounciness() -> f32;
            inst fn get_bouncyness() -> f32;
            inst fn get_dynamicFriction() -> f32;
            inst fn get_dynamicFriction2() -> f32;
            inst fn get_frictionCombine() -> crate::UnityEngine::PhysicMaterialCombine;
            inst fn get_frictionDirection() -> crate::UnityEngine::Vector3;
            inst fn get_frictionDirection2() -> crate::UnityEngine::Vector3;
            inst fn get_staticFriction() -> f32;
            inst fn get_staticFriction2() -> f32;
            inst fn set_bounceCombine(value: crate::UnityEngine::PhysicMaterialCombine);
            inst fn set_bounciness(value: f32);
            inst fn set_bouncyness(value: f32);
            inst fn set_dynamicFriction(value: f32);
            inst fn set_dynamicFriction2(value: f32);
            inst fn set_frictionCombine(value: crate::UnityEngine::PhysicMaterialCombine);
            inst fn set_frictionDirection(value: crate::UnityEngine::Vector3);
            inst fn set_frictionDirection2(value: crate::UnityEngine::Vector3);
            inst fn set_staticFriction(value: f32);
            inst fn set_staticFriction2(value: f32);
        }
    }
}
