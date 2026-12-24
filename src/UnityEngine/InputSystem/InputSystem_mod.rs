use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSystem", feature = "UnityEngine+InputSystem+InputSystem")]
    class InputSystem: __il::Il2CppObject {
        consts {
            kAssemblyVersion: &'static str = "1.19.0";
            kDocUrl: &'static str = "https://docs.unity3d.com/Packages/com.unity.inputsystem@1.19";
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputSystem+DeltaStateEventBuffer")]
            pub DeltaStateEventBuffer = crate::UnityEngine::InputSystem::InputSystem_DeltaStateEventBuffer;
            #[cfg(feature = "UnityEngine+InputSystem+InputSystem+StateEventBuffer")]
            pub StateEventBuffer = crate::UnityEngine::InputSystem::InputSystem_StateEventBuffer;
        }
        methods {
            static fn AddDeviceUsage_Il2CppString0(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, usage: __il::Gc<__il::Il2CppString>) = "AddDeviceUsage";
            static fn AddDeviceUsage_InternedString1(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, usage: crate::UnityEngine::InputSystem::Utilities::InternedString) = "AddDeviceUsage";
            static fn AddDevice_Il2CppString1<TDevice>(name: __il::Gc<__il::Il2CppString>) -> TDevice = "AddDevice";
            static fn AddDevice_Il2CppString_Il2CppString_Il2CppString0(layout: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, variants: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "AddDevice";
            static fn AddDevice_InputDevice3(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = "AddDevice";
            static fn AddDevice_InputDeviceDescription2(description: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "AddDevice";
            static fn DisableActions(triggerSetupChanged: bool);
            static fn DisableAllEnabledActions();
            static fn DisableDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, keepSendingEvents: bool);
            static fn EnableActions();
            static fn EnableDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            static fn EnsureInitialized();
            static fn FindControl(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            static fn FindControls_ByRefMut2<TControl>(path: __il::Gc<__il::Il2CppString>, controls: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlList_1<TControl>>) -> i32 = "FindControls";
            static fn FindControls_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>> = "FindControls";
            static fn FindControls_Il2CppString1<TControl>(path: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::InputControlList_1<TControl> = "FindControls";
            static fn FlushDisconnectedDevices();
            static fn GetDeviceById(deviceId: i32) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            static fn GetDevice_1<TDevice>() -> TDevice = "GetDevice";
            static fn GetDevice_Il2CppString0(nameOrLayout: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "GetDevice";
            static fn GetDevice_Il2CppString4<TDevice>(usage: __il::Gc<__il::Il2CppString>) -> TDevice = "GetDevice";
            static fn GetDevice_InternedString3<TDevice>(usage: crate::UnityEngine::InputSystem::Utilities::InternedString) -> TDevice = "GetDevice";
            static fn GetDevice_Type2(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "GetDevice";
            static fn GetNameOfBaseLayout(layoutName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetUnsupportedDevices_0() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>> = "GetUnsupportedDevices";
            static fn GetUnsupportedDevices_List_1_1(descriptions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>>) -> i32 = "GetUnsupportedDevices";
            static fn InitializeInPlayer(runtime: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputRuntime>, settings: __il::Gc<crate::UnityEngine::InputSystem::InputSettings>);
            static fn IsFirstLayoutBasedOnSecond(firstLayoutName: __il::Gc<__il::Il2CppString>, secondLayoutName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn ListEnabledActions_0() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>> = "ListEnabledActions";
            static fn ListEnabledActions_List_1_1(actions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::InputSystem::InputAction>>>) -> i32 = "ListEnabledActions";
            static fn ListInteractions() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn ListLayouts() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn ListLayoutsBasedOn(baseLayout: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn ListProcessors() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            static fn LoadLayout_1<TControl>() -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout> = "LoadLayout";
            static fn LoadLayout_Il2CppString0(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout> = "LoadLayout";
            static fn PauseHaptics();
            static fn PerformDefaultPluginInitialization();
            static fn QueueConfigChangeEvent(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, _cordl_time: f64);
            static fn QueueDeltaStateEvent<TDelta>(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, delta: TDelta, _cordl_time: f64);
            static fn QueueEvent_ByRefMut1<TEvent>(inputEvent: __il::ByRefMut<TEvent>) = "QueueEvent";
            static fn QueueEvent_InputEventPtr0(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "QueueEvent";
            static fn QueueStateEvent<TState>(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, state: TState, _cordl_time: f64);
            static fn QueueTextEvent(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, character: __il::Il2CppChar, _cordl_time: f64);
            static fn RegisterBindingComposite_Il2CppString1<T>(name: __il::Gc<__il::Il2CppString>) = "RegisterBindingComposite";
            static fn RegisterBindingComposite_Type_Il2CppString0(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) = "RegisterBindingComposite";
            static fn RegisterInteraction_Il2CppString1<T>(name: __il::Gc<__il::Il2CppString>) = "RegisterInteraction";
            static fn RegisterInteraction_Type_Il2CppString0(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) = "RegisterInteraction";
            static fn RegisterLayoutBuilder(buildMethod: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>>>, name: __il::Gc<__il::Il2CppString>, baseLayout: __il::Gc<__il::Il2CppString>, matches: crate::System::Nullable_1<crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher>);
            static fn RegisterLayoutMatcher_Il2CppString_InputDeviceMatcher0(layoutName: __il::Gc<__il::Il2CppString>, matcher: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher) = "RegisterLayoutMatcher";
            static fn RegisterLayoutMatcher_InputDeviceMatcher1<TDevice>(matcher: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher) = "RegisterLayoutMatcher";
            static fn RegisterLayoutOverride(json: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>);
            static fn RegisterLayout_Il2CppString_Il2CppString_Nullable_1_2(json: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, matches: crate::System::Nullable_1<crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher>) = "RegisterLayout";
            static fn RegisterLayout_Il2CppString_Nullable_1_1<T>(name: __il::Gc<__il::Il2CppString>, matches: crate::System::Nullable_1<crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher>) = "RegisterLayout";
            static fn RegisterLayout_Type_Il2CppString_Nullable_1_0(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, matches: crate::System::Nullable_1<crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher>) = "RegisterLayout";
            static fn RegisterPrecompiledLayout<TDevice>(metadata: __il::Gc<__il::Il2CppString>);
            static fn RegisterProcessor_Il2CppString1<T>(name: __il::Gc<__il::Il2CppString>) = "RegisterProcessor";
            static fn RegisterProcessor_Type_Il2CppString0(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) = "RegisterProcessor";
            static fn RemoveDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            static fn RemoveDeviceUsage_Il2CppString0(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, usage: __il::Gc<__il::Il2CppString>) = "RemoveDeviceUsage";
            static fn RemoveDeviceUsage_InternedString1(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, usage: crate::UnityEngine::InputSystem::Utilities::InternedString) = "RemoveDeviceUsage";
            static fn RemoveLayout(name: __il::Gc<__il::Il2CppString>);
            static fn ResetDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, alsoResetDontResetControls: bool);
            static fn ResetHaptics();
            static fn ResumeHaptics();
            static fn RunInitialUpdate();
            static fn RunInitializeInPlayer();
            static fn SetDeviceUsage_Il2CppString0(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, usage: __il::Gc<__il::Il2CppString>) = "SetDeviceUsage";
            static fn SetDeviceUsage_InternedString1(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, usage: crate::UnityEngine::InputSystem::Utilities::InternedString) = "SetDeviceUsage";
            static fn TryFindMatchingLayout(deviceDescription: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription) -> __il::Gc<__il::Il2CppString>;
            static fn TryGetBindingComposite(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            static fn TryGetInteraction(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            static fn TryGetProcessor(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Type>;
            static fn TryResetDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            static fn TrySyncDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            static fn Update_0() = "Update";
            static fn Update_InputUpdateType1(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) = "Update";
            static fn add_onActionChange(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppObject>, crate::UnityEngine::InputSystem::InputActionChange>>);
            static fn add_onActionsChange(value: __il::Gc<crate::System::Action>);
            static fn add_onAfterUpdate(value: __il::Gc<crate::System::Action>);
            static fn add_onBeforeUpdate(value: __il::Gc<crate::System::Action>);
            static fn add_onDeviceChange(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::InputDeviceChange>>);
            static fn add_onDeviceCommand(value: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommandDelegate>);
            static fn add_onFindLayoutForDevice(value: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputDeviceFindControlLayoutDelegate>);
            static fn add_onLayoutChange(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::InputSystem::InputControlLayoutChange>>);
            static fn add_onSettingsChange(value: __il::Gc<crate::System::Action>);
            static fn get_actions() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>;
            static fn get_devices() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>;
            static fn get_disconnectedDevices() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>;
            static fn get_isProcessingEvents() -> bool;
            static fn get_metrics() -> crate::UnityEngine::InputSystem::LowLevel::InputMetrics;
            static fn get_onAnyButtonPress() -> __il::Gc<crate::System::IObservable_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>>;
            static fn get_onEvent() -> crate::UnityEngine::InputSystem::LowLevel::InputEventListener;
            static fn get_pollingFrequency() -> f32;
            static fn get_remoting() -> __il::Gc<crate::UnityEngine::InputSystem::InputRemoting>;
            static fn get_runInBackground() -> bool;
            static fn get_scrollWheelDeltaPerTick() -> f32;
            static fn get_settings() -> __il::Gc<crate::UnityEngine::InputSystem::InputSettings>;
            static fn get_version() -> __il::Gc<crate::System::Version>;
            static fn remove_onActionChange(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppObject>, crate::UnityEngine::InputSystem::InputActionChange>>);
            static fn remove_onActionsChange(value: __il::Gc<crate::System::Action>);
            static fn remove_onAfterUpdate(value: __il::Gc<crate::System::Action>);
            static fn remove_onBeforeUpdate(value: __il::Gc<crate::System::Action>);
            static fn remove_onDeviceChange(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::InputDeviceChange>>);
            static fn remove_onDeviceCommand(value: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommandDelegate>);
            static fn remove_onFindLayoutForDevice(value: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputDeviceFindControlLayoutDelegate>);
            static fn remove_onLayoutChange(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::InputSystem::InputControlLayoutChange>>);
            static fn remove_onSettingsChange(value: __il::Gc<crate::System::Action>);
            static fn set_actions(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>);
            static fn set_onEvent(value: crate::UnityEngine::InputSystem::LowLevel::InputEventListener);
            static fn set_pollingFrequency(value: f32);
            static fn set_runInBackground(value: bool);
            static fn set_settings(value: __il::Gc<crate::UnityEngine::InputSystem::InputSettings>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputSystem+DeltaStateEventBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSystem/DeltaStateEventBuffer", feature = "UnityEngine+InputSystem+InputSystem+DeltaStateEventBuffer")]
    struct InputSystem_DeltaStateEventBuffer {
        fields {
            pub stateEvent: crate::UnityEngine::InputSystem::LowLevel::DeltaStateEvent,
            pub data: crate::UnityEngine::InputSystem::InputSystem_DeltaStateEventBuffer__data_e__FixedBuffer,
        }
        consts {
            kMaxSize: i32 = 512i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputSystem+DeltaStateEventBuffer+_data_e__FixedBuffer")]
            pub _data_e__FixedBuffer = crate::UnityEngine::InputSystem::InputSystem_DeltaStateEventBuffer__data_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputSystem+DeltaStateEventBuffer+_data_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSystem/DeltaStateEventBuffer/<data>e__FixedBuffer", feature = "UnityEngine+InputSystem+InputSystem+DeltaStateEventBuffer+_data_e__FixedBuffer")]
    struct InputSystem_DeltaStateEventBuffer__data_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<510, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputSystem+StateEventBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSystem/StateEventBuffer", feature = "UnityEngine+InputSystem+InputSystem+StateEventBuffer")]
    struct InputSystem_StateEventBuffer {
        fields {
            pub stateEvent: crate::UnityEngine::InputSystem::LowLevel::StateEvent,
            pub data: crate::UnityEngine::InputSystem::InputSystem_StateEventBuffer__data_e__FixedBuffer,
        }
        consts {
            kMaxSize: i32 = 512i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputSystem+StateEventBuffer+_data_e__FixedBuffer")]
            pub _data_e__FixedBuffer = crate::UnityEngine::InputSystem::InputSystem_StateEventBuffer__data_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputSystem+StateEventBuffer+_data_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputSystem/StateEventBuffer/<data>e__FixedBuffer", feature = "UnityEngine+InputSystem+InputSystem+StateEventBuffer+_data_e__FixedBuffer")]
    struct InputSystem_StateEventBuffer__data_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<510, u8>,
        }
    }
}
