use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ConstantForce")]
cordl_type! {
    #[il2cpp("UnityEngine", "ConstantForce", feature = "UnityEngine+ConstantForce")]
    class ConstantForce: crate::UnityEngine::Behaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_force() -> crate::UnityEngine::Vector3;
            static fn get_force_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_relativeForce() -> crate::UnityEngine::Vector3;
            static fn get_relativeForce_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_relativeTorque() -> crate::UnityEngine::Vector3;
            static fn get_relativeTorque_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn get_torque() -> crate::UnityEngine::Vector3;
            static fn get_torque_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector3>);
            inst fn set_force(value: crate::UnityEngine::Vector3);
            static fn set_force_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_relativeForce(value: crate::UnityEngine::Vector3);
            static fn set_relativeForce_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_relativeTorque(value: crate::UnityEngine::Vector3);
            static fn set_relativeTorque_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
            inst fn set_torque(value: crate::UnityEngine::Vector3);
            static fn set_torque_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector3>);
        }
    }
}
