use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Event")]
cordl_type! {
    #[il2cpp("UnityEngine", "Event", feature = "UnityEngine+Event")]
    class Event: __il::Il2CppObject {
        fields {
            pub m_Ptr: crate::System::IntPtr,
        }
        consts {
            scrollWheelDeltaPerTick: f32 = 3f32;
        }
        types {
            #[cfg(feature = "UnityEngine+Event+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::Event_BindingsMarshaller;
        }
        methods {
            inst fn CopyFrom(e: __il::Gc<crate::UnityEngine::Event>);
            inst fn CopyFromPtr(ptr: crate::System::IntPtr);
            static fn CopyFromPtr_Injected(_unity_self: crate::System::IntPtr, ptr: crate::System::IntPtr);
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(1) fn Finalize();
            static fn GetDoubleClickTime() -> i32;
            static fn GetEventAtIndex(index: i32, outEvent: __il::Gc<crate::UnityEngine::Event>);
            static fn GetEventAtIndex_Injected(index: i32, outEvent: crate::System::IntPtr);
            static fn GetEventCount() -> i32;
            virtual(2) fn GetHashCode() -> i32;
            static fn Internal_Create(displayIndex: i32) -> crate::System::IntPtr;
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            static fn Internal_MakeMasterEventCurrent(displayIndex: i32);
            static fn Internal_SetNativeEvent(ptr: crate::System::IntPtr);
            inst fn Internal_Use();
            static fn Internal_Use_Injected(_unity_self: crate::System::IntPtr);
            static fn KeyboardEvent(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::Event>;
            ctor fn New_0();
            ctor fn New_i32_1(displayIndex: i32);
            static fn PopEvent(outEvent: __il::Gc<crate::UnityEngine::Event>) -> bool;
            static fn PopEvent_Injected(outEvent: crate::System::IntPtr) -> bool;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn Use();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(displayIndex: i32) = ".ctor";
            inst fn get_Internal_keyCode() -> crate::UnityEngine::KeyCode;
            static fn get_Internal_keyCode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::KeyCode;
            inst fn get_alt() -> bool;
            inst fn get_button() -> i32;
            static fn get_button_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_capsLock() -> bool;
            inst fn get_character() -> char;
            static fn get_character_Injected(_unity_self: crate::System::IntPtr) -> char;
            inst fn get_clickCount() -> i32;
            static fn get_clickCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_command() -> bool;
            inst fn get_commandName() -> __il::Gc<__il::Il2CppString>;
            static fn get_commandName_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn get_control() -> bool;
            static fn get_current() -> __il::Gc<crate::UnityEngine::Event>;
            inst fn get_delta() -> crate::UnityEngine::Vector2;
            static fn get_delta_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_displayIndex() -> i32;
            static fn get_displayIndex_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_functionKey() -> bool;
            inst fn get_isDirectManipulationDevice() -> bool;
            inst fn get_isKey() -> bool;
            inst fn get_isMouse() -> bool;
            inst fn get_isScrollWheel() -> bool;
            inst fn get_keyCode() -> crate::UnityEngine::KeyCode;
            inst fn get_modifiers() -> crate::UnityEngine::EventModifiers;
            static fn get_modifiers_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::EventModifiers;
            inst fn get_mousePosition() -> crate::UnityEngine::Vector2;
            static fn get_mousePosition_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_numeric() -> bool;
            inst fn get_penStatus() -> crate::UnityEngine::PenStatus;
            static fn get_penStatus_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::PenStatus;
            inst fn get_pointerType() -> crate::UnityEngine::PointerType;
            static fn get_pointerType_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::PointerType;
            inst fn get_pressure() -> f32;
            static fn get_pressure_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_rawType() -> crate::UnityEngine::EventType;
            static fn get_rawType_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::EventType;
            inst fn get_shift() -> bool;
            inst fn get_tilt() -> crate::UnityEngine::Vector2;
            static fn get_tilt_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_twist() -> f32;
            static fn get_twist_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn get_type() -> crate::UnityEngine::EventType;
            static fn get_type_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::EventType;
            inst fn set_Internal_keyCode(value: crate::UnityEngine::KeyCode);
            static fn set_Internal_keyCode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::KeyCode);
            inst fn set_character(value: char);
            static fn set_character_Injected(_unity_self: crate::System::IntPtr, value: char);
            inst fn set_commandName(value: __il::Gc<__il::Il2CppString>);
            static fn set_commandName_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn set_current(value: __il::Gc<crate::UnityEngine::Event>);
            inst fn set_delta(value: crate::UnityEngine::Vector2);
            static fn set_delta_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_displayIndex(value: i32);
            static fn set_displayIndex_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_keyCode(value: crate::UnityEngine::KeyCode);
            inst fn set_modifiers(value: crate::UnityEngine::EventModifiers);
            static fn set_modifiers_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::EventModifiers);
            inst fn set_mousePosition(value: crate::UnityEngine::Vector2);
            static fn set_mousePosition_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_type(value: crate::UnityEngine::EventType);
            static fn set_type_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::EventType);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Event+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "Event/BindingsMarshaller", feature = "UnityEngine+Event+BindingsMarshaller")]
    class Event_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToNative(e: __il::Gc<crate::UnityEngine::Event>) -> crate::System::IntPtr;
        }
    }
}
