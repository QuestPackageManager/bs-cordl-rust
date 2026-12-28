use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+DeltaStateEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "DeltaStateEvent", feature = "UnityEngine+InputSystem+LowLevel+DeltaStateEvent")]
    struct DeltaStateEvent, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputEventTypeInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<29, u8>,
        }
        accessors {
            safe fn baseEvent, set_baseEvent: crate::UnityEngine::InputSystem::LowLevel::InputEvent = 0x0;
            safe fn stateFormat, set_stateFormat: crate::UnityEngine::InputSystem::Utilities::FourCC = 0x14;
            safe fn stateOffset, set_stateOffset: u32 = 0x18;
            safe fn stateData, set_stateData: crate::UnityEngine::InputSystem::LowLevel::DeltaStateEvent__stateData_e__FixedBuffer = 0x1c;
        }
        consts {
            Type: i32 = 1145852993i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+DeltaStateEvent+_stateData_e__FixedBuffer")]
            pub _stateData_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::DeltaStateEvent__stateData_e__FixedBuffer;
        }
        methods {
            static fn FromUnchecked(ptr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> __il::Gc<__il::Il2CppObject>;
            static fn From_InputControl_ByRefMut_Allocator1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>, allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeArray_1<u8> = "From";
            static fn From_InputEventPtr0(ptr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> __il::Gc<__il::Il2CppObject> = "From";
            inst fn ToEventPtr() -> crate::UnityEngine::InputSystem::LowLevel::InputEventPtr;
            inst fn get_deltaState() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_deltaStateSizeInBytes() -> u32;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+DeltaStateEvent+_stateData_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "DeltaStateEvent/<stateData>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+DeltaStateEvent+_stateData_e__FixedBuffer")]
    struct DeltaStateEvent__stateData_e__FixedBuffer {
        fields {
            pub FixedElementField: u8,
        }
    }
}
