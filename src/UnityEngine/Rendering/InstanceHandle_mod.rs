use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceHandle", feature = "UnityEngine+Rendering+InstanceHandle")]
    struct InstanceHandle {
        implements {
            crate::System::IComparable_1<crate::UnityEngine::Rendering::InstanceHandle>,
            crate::System::IEquatable_1<crate::UnityEngine::Rendering::InstanceHandle>,
        }
        fields {
            pub _index_k__BackingField: i32,
        }
        methods {
            inst fn CompareTo(other: crate::UnityEngine::Rendering::InstanceHandle) -> i32;
            static fn Create(instanceIndex: i32, instanceType: crate::UnityEngine::Rendering::InstanceType) -> crate::UnityEngine::Rendering::InstanceHandle;
            inst fn Equals(other: crate::UnityEngine::Rendering::InstanceHandle) -> bool;
            static fn FromInt(value: i32) -> crate::UnityEngine::Rendering::InstanceHandle;
            virtual(2) fn GetHashCode() -> i32;
            inst fn get_index() -> i32;
            inst fn get_instanceIndex() -> i32;
            inst fn get_type() -> crate::UnityEngine::Rendering::InstanceType;
            inst fn get_valid() -> bool;
            inst fn set_index(value: i32);
        }
    }
}
