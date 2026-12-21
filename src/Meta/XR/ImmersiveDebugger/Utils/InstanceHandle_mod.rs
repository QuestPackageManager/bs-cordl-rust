use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+ImmersiveDebugger+Utils+InstanceHandle")]
cordl_type! {
    #[il2cpp("Meta.XR.ImmersiveDebugger.Utils", "InstanceHandle", feature = "Meta+XR+ImmersiveDebugger+Utils+InstanceHandle")]
    struct InstanceHandle {
        implements {
            crate::System::IEquatable_1<crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle>,
        }
        fields {
            pub _Instance_k__BackingField: __il::Gc<crate::UnityEngine::Object>,
            pub _Type_k__BackingField: __il::Gc<crate::System::Type>,
            pub _InstanceId_k__BackingField: i32,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InstanceHandle0(other: crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            static fn Static(_cordl_type: __il::Gc<crate::System::Type>) -> crate::Meta::XR::ImmersiveDebugger::Utils::InstanceHandle;
            inst fn _ctor_Scene1(scene: crate::UnityEngine::SceneManagement::Scene) = ".ctor";
            inst fn _ctor_Type_Object0(_cordl_type: __il::Gc<crate::System::Type>, instance: __il::Gc<crate::UnityEngine::Object>) = ".ctor";
            inst fn get_Instance() -> __il::Gc<crate::UnityEngine::Object>;
            inst fn get_InstanceId() -> i32;
            inst fn get_IsStatic() -> bool;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
            inst fn get_Valid() -> bool;
        }
    }
}
