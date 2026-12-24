use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+VFX+Utility+VFXRigidBodyCollisionEventBinder")]
cordl_type! {
    #[il2cpp("UnityEngine.VFX.Utility", "VFXRigidBodyCollisionEventBinder", feature = "UnityEngine+VFX+Utility+VFXRigidBodyCollisionEventBinder")]
    class VFXRigidBodyCollisionEventBinder: crate::UnityEngine::VFX::Utility::VFXEventBinderBase, marker = UnityObject {
        fields {
            pub positionParameter: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
            pub directionParameter: __il::Gc<crate::UnityEngine::VFX::Utility::ExposedProperty>,
        }
        methods {
            ctor fn New();
            inst fn OnCollisionEnter(collision: __il::Gc<crate::UnityEngine::Collision>);
            virtual(5) fn SetEventAttribute(parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
