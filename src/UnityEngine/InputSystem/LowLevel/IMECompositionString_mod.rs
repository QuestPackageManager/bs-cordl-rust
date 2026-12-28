use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IMECompositionString")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IMECompositionString", feature = "UnityEngine+InputSystem+LowLevel+IMECompositionString")]
    struct IMECompositionString, default = zeroed {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<__il::Il2CppChar>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<132, u32>,
        }
        accessors {
            safe fn _cordl_size, set__cordl_size: i32 = 0x0;
            safe fn buffer, set_buffer: crate::UnityEngine::InputSystem::LowLevel::IMECompositionString__buffer_e__FixedBuffer = 0x4;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+IMECompositionString+Enumerator")]
            pub Enumerator = crate::UnityEngine::InputSystem::LowLevel::IMECompositionString_Enumerator;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+IMECompositionString+_buffer_e__FixedBuffer")]
            pub _buffer_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::IMECompositionString__buffer_e__FixedBuffer;
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Il2CppChar>>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(characters: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> __il::Il2CppChar;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IMECompositionString+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IMECompositionString/Enumerator", feature = "UnityEngine+InputSystem+LowLevel+IMECompositionString+Enumerator")]
    struct IMECompositionString_Enumerator {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Il2CppChar>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_CompositionString: crate::UnityEngine::InputSystem::LowLevel::IMECompositionString,
            pub m_CurrentCharacter: __il::Il2CppChar,
            pub m_CurrentIndex: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(compositionString: crate::UnityEngine::InputSystem::LowLevel::IMECompositionString) = ".ctor";
            inst fn get_Current() -> __il::Il2CppChar;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IMECompositionString+_buffer_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IMECompositionString/<buffer>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+IMECompositionString+_buffer_e__FixedBuffer")]
    struct IMECompositionString__buffer_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: __il::Il2CppChar,
            __cordl_padding: crate::__cordl::Padding<126, u8>,
        }
    }
}
