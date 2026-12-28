use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+StateEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "StateEvent", feature = "UnityEngine+InputSystem+LowLevel+StateEvent")]
    struct StateEvent, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputEventTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<25, u8>,
        }
        accessors {
            safe fn baseEvent, set_baseEvent: crate::UnityEngine::InputSystem::LowLevel::InputEvent = 0x0;
            safe fn stateFormat, set_stateFormat: crate::UnityEngine::InputSystem::Utilities::FourCC = 0x14;
            safe fn stateData, set_stateData: crate::UnityEngine::InputSystem::LowLevel::StateEvent__stateData_e__FixedBuffer = 0x18;
        }
        consts {
            Type: i32 = 1398030676i32;
            kStateDataSizeToSubtract: i32 = 1i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+StateEvent+_stateData_e__FixedBuffer")]
            pub _stateData_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::StateEvent__stateData_e__FixedBuffer;
        }
        methods {
            static fn FromDefaultStateFor(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, eventPtr: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>, allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeArray_1<u8>;
            static fn FromUnchecked(ptr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> __il::Gc<__il::Il2CppObject>;
            static fn From_InputDevice_ByRefMut_Allocator1(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, eventPtr: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>, allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeArray_1<u8> = "From";
            static fn From_InputDevice_ByRefMut_Allocator__cordl_bool2(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, eventPtr: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>, allocator: crate::Unity::Collections::Allocator, useDefaultState: bool) -> crate::Unity::Collections::NativeArray_1<u8> = "From";
            static fn From_InputEventPtr0(ptr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> __il::Gc<__il::Il2CppObject> = "From";
            static fn GetEventSizeWithPayload<TState>() -> i32;
            inst fn GetState_0<TState>() -> TState = "GetState";
            static fn GetState_InputEventPtr1<TState>(ptr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> TState = "GetState";
            inst fn ToEventPtr() -> crate::UnityEngine::InputSystem::LowLevel::InputEventPtr;
            inst fn get_state() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_stateSizeInBytes() -> u32;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+StateEvent+_stateData_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "StateEvent/<stateData>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+StateEvent+_stateData_e__FixedBuffer")]
    struct StateEvent__stateData_e__FixedBuffer {
        fields {
            pub FixedElementField: u8,
        }
    }
}
