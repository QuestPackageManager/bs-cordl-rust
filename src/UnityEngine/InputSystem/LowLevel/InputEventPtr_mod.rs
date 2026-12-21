use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEventPtr")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEventPtr", feature = "UnityEngine+InputSystem+LowLevel+InputEventPtr")]
    struct InputEventPtr {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>,
        }
        fields {
            pub m_EventPtr: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputEventPtr0(other: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool = "Equals";
            static fn From(eventPtr: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::InputSystem::LowLevel::InputEventPtr;
            static fn FromInputEventPtr(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> __il::Gc<__il::Il2CppObject>;
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsA<TOtherEvent>() -> bool;
            inst fn Next() -> crate::UnityEngine::InputSystem::LowLevel::InputEventPtr;
            inst fn ToPointer() -> __il::Gc<__il::Il2CppObject>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(eventPtr: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_data() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_deviceId() -> i32;
            inst fn get_handled() -> bool;
            inst fn get_id() -> i32;
            inst fn get_internalTime() -> f64;
            inst fn get_sizeInBytes() -> u32;
            inst fn get_stateFormat() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_stateOffset() -> u32;
            inst fn get_stateSizeInBytes() -> u32;
            inst fn get_time() -> f64;
            inst fn get_type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_valid() -> bool;
            static fn op_Equality(left: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, right: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool;
            static fn op_Implicit_Il2CppObject0(eventPtr: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::InputSystem::LowLevel::InputEventPtr = "op_Implicit";
            static fn op_Implicit_InputEventPtr1(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> __il::Gc<__il::Il2CppObject> = "op_Implicit";
            static fn op_Inequality(left: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, right: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool;
            inst fn set_deviceId(value: i32);
            inst fn set_handled(value: bool);
            inst fn set_id(value: i32);
            inst fn set_internalTime(value: f64);
            inst fn set_time(value: f64);
        }
    }
}
