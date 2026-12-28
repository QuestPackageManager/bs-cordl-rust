use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputEvent", feature = "UnityEngine+InputSystem+LowLevel+InputEvent")]
    struct InputEvent, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<20, u8>,
        }
        accessors {
            safe fn m_Event, set_m_Event: crate::UnityEngineInternal::Input::NativeInputEvent = 0x0;
        }
        consts {
            InvalidEventId: i32 = 0i32;
            kAlignment: i32 = 4i32;
            kBaseEventSize: i32 = 20i32;
            kHandledMask: u32 = 2147483648u32;
            kIdMask: u32 = 2147483647u32;
        }
        methods {
            static fn Equals(first: __il::Gc<__il::Il2CppObject>, second: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetNextInMemory(currentPtr: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetNextInMemoryChecked(currentPtr: __il::Gc<__il::Il2CppObject>, buffer: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer>) -> __il::Gc<__il::Il2CppObject>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(_cordl_type: crate::UnityEngine::InputSystem::Utilities::FourCC, sizeInBytes: i32, deviceId: i32, _cordl_time: f64) = ".ctor";
            inst fn get_deviceId() -> i32;
            inst fn get_eventId() -> i32;
            inst fn get_handled() -> bool;
            inst fn get_internalTime() -> f64;
            inst fn get_sizeInBytes() -> u32;
            inst fn get_time() -> f64;
            inst fn get_type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn set_deviceId(value: i32);
            inst fn set_eventId(value: i32);
            inst fn set_handled(value: bool);
            inst fn set_internalTime(value: f64);
            inst fn set_sizeInBytes(value: u32);
            inst fn set_time(value: f64);
            inst fn set_type(value: crate::UnityEngine::InputSystem::Utilities::FourCC);
        }
    }
}
