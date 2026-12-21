use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Touchscreen")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "Touchscreen", feature = "UnityEngine+InputSystem+Touchscreen")]
    class Touchscreen: crate::UnityEngine::InputSystem::Pointer {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::ICustomDeviceReset,
            crate::UnityEngine::InputSystem::LowLevel::IEventMerger,
            crate::UnityEngine::InputSystem::LowLevel::IInputStateCallbackReceiver,
        }
        fields {
            pub _primaryTouch_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>,
            pub _touches_k__BackingField: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            static fn MergeForward(currentEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, nextEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool;
            ctor fn New();
            inst fn OnNextUpdate();
            virtual(19) fn OnRemoved();
            inst fn OnStateEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            static fn TriggerTap(control: __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>, state: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::TouchState>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr);
            inst fn UnityEngine_InputSystem_LowLevel_ICustomDeviceReset_Reset() = "UnityEngine.InputSystem.LowLevel.ICustomDeviceReset.Reset";
            inst fn UnityEngine_InputSystem_LowLevel_IEventMerger_MergeForward(currentEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, nextEventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool = "UnityEngine.InputSystem.LowLevel.IEventMerger.MergeForward";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateCallbackReceiver_GetStateOffsetForEvent(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, offset: __il::ByRefMut<u32>) -> bool = "UnityEngine.InputSystem.LowLevel.IInputStateCallbackReceiver.GetStateOffsetForEvent";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateCallbackReceiver_OnNextUpdate() = "UnityEngine.InputSystem.LowLevel.IInputStateCallbackReceiver.OnNextUpdate";
            inst fn UnityEngine_InputSystem_LowLevel_IInputStateCallbackReceiver_OnStateEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "UnityEngine.InputSystem.LowLevel.IInputStateCallbackReceiver.OnStateEvent";
            inst fn _ctor() = ".ctor";
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>;
            inst fn get_primaryTouch() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>;
            inst fn get_touchControlArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>>>;
            inst fn get_touches() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::Touchscreen>);
            inst fn set_primaryTouch(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>);
            inst fn set_touchControlArray(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>>>);
            inst fn set_touches(value: crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::Controls::TouchControl>>);
        }
    }
}
