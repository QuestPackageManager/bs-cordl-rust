use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputManager")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputManager", feature = "UnityEngine+InputSystem+InputManager")]
    class InputManager: __il::Il2CppObject {
        fields {
            pub m_CustomTypesRegistered: bool,
            pub m_LayoutRegistrationVersion: i32,
            pub m_InputEventHandledPolicy: crate::UnityEngine::InputSystem::LowLevel::InputEventHandledPolicy,
            pub m_Layouts: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Collection,
            pub m_Processors: crate::UnityEngine::InputSystem::Utilities::TypeTable,
            pub m_Interactions: crate::UnityEngine::InputSystem::Utilities::TypeTable,
            pub m_Composites: crate::UnityEngine::InputSystem::Utilities::TypeTable,
            pub m_DevicesCount: i32,
            pub m_Devices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
            pub m_DevicesById: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
            pub m_AvailableDeviceCount: i32,
            pub m_AvailableDevices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputManager_AvailableDevice>>,
            pub m_DisconnectedDevicesCount: i32,
            pub m_DisconnectedDevices: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
            pub m_UpdateMask: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType,
            pub m_CurrentUpdate: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType,
            pub m_StateBuffers: crate::UnityEngine::InputSystem::LowLevel::InputStateBuffers,
            pub m_ScrollDeltaBehavior: crate::UnityEngine::InputSystem::InputSettings_ScrollDeltaBehavior,
            pub m_DeviceChangeListeners: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::InputDeviceChange>>>,
            pub m_DeviceStateChangeListeners: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>>,
            pub m_DeviceFindLayoutCallbacks: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::UnityEngine::InputSystem::Layouts::InputDeviceFindControlLayoutDelegate>>,
            pub m_DeviceCommandCallbacks: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommandDelegate>>,
            pub m_LayoutChangeListeners: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::InputSystem::InputControlLayoutChange>>>,
            pub m_EventListeners: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action_2<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>>,
            pub m_BeforeUpdateListeners: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action>>,
            pub m_AfterUpdateListeners: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action>>,
            pub m_SettingsChangedListeners: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action>>,
            pub m_ActionsChangedListeners: crate::UnityEngine::InputSystem::Utilities::CallbackArray_1<__il::Gc<crate::System::Action>>,
            pub m_NativeBeforeUpdateHooked: bool,
            pub m_HaveDevicesWithStateCallbackReceivers: bool,
            pub m_HasFocus: bool,
            pub m_DiscardOutOfFocusEvents: bool,
            pub m_FocusRegainedTime: f64,
            pub m_InputEventStream: crate::UnityEngine::InputSystem::LowLevel::InputEventStream,
            pub m_DeviceFindExecuteCommandDelegate: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceExecuteCommandDelegate>,
            pub m_DeviceFindExecuteCommandDeviceId: i32,
            pub m_Runtime: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputRuntime>,
            pub m_Metrics: crate::UnityEngine::InputSystem::LowLevel::InputMetrics,
            pub m_Settings: __il::Gc<crate::UnityEngine::InputSystem::InputSettings>,
            pub m_OptimizedControlsFeatureEnabled: bool,
            pub m_ReadValueCachingFeatureEnabled: bool,
            pub m_ParanoidReadValueCachingChecksEnabled: bool,
            pub m_Actions: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>,
            pub m_ShouldMakeCurrentlyUpdatingDeviceCurrent: bool,
            pub m_StateChangeMonitors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputManager_StateChangeMonitorsForDevice>>,
            pub m_StateChangeMonitorTimeouts: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<crate::UnityEngine::InputSystem::InputManager_StateChangeMonitorTimeout>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputManager+AvailableDevice")]
            pub AvailableDevice = crate::UnityEngine::InputSystem::InputManager_AvailableDevice;
            #[cfg(feature = "UnityEngine+InputSystem+InputManager+DeviceDisableScope")]
            pub DeviceDisableScope = crate::UnityEngine::InputSystem::InputManager_DeviceDisableScope;
            #[cfg(feature = "UnityEngine+InputSystem+InputManager+StateChangeMonitorListener")]
            pub StateChangeMonitorListener = crate::UnityEngine::InputSystem::InputManager_StateChangeMonitorListener;
            #[cfg(feature = "UnityEngine+InputSystem+InputManager+StateChangeMonitorTimeout")]
            pub StateChangeMonitorTimeout = crate::UnityEngine::InputSystem::InputManager_StateChangeMonitorTimeout;
            #[cfg(feature = "UnityEngine+InputSystem+InputManager+StateChangeMonitorsForDevice")]
            pub StateChangeMonitorsForDevice = crate::UnityEngine::InputSystem::InputManager_StateChangeMonitorsForDevice;
        }
        methods {
            inst fn AddAvailableDevicesMatchingDescription(matcher: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher, layout: crate::UnityEngine::InputSystem::Utilities::InternedString);
            inst fn AddAvailableDevicesThatAreNowRecognized();
            inst fn AddDeviceUsage(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, usage: crate::UnityEngine::InputSystem::Utilities::InternedString);
            inst fn AddDevice_Il2CppString_Il2CppString_InternedString1(layout: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, variants: crate::UnityEngine::InputSystem::Utilities::InternedString) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "AddDevice";
            inst fn AddDevice_InputDevice3(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = "AddDevice";
            inst fn AddDevice_InputDeviceDescription4(description: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "AddDevice";
            inst fn AddDevice_InputDeviceDescription_InternedString_Il2CppString_i32_InputDevice_DeviceFlags6(description: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription, layout: crate::UnityEngine::InputSystem::Utilities::InternedString, deviceName: __il::Gc<__il::Il2CppString>, deviceId: i32, deviceFlags: crate::UnityEngine::InputSystem::InputDevice_DeviceFlags) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "AddDevice";
            inst fn AddDevice_InputDeviceDescription__cordl_bool_Il2CppString_i32_InputDevice_DeviceFlags5(description: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription, throwIfNoLayoutFound: bool, deviceName: __il::Gc<__il::Il2CppString>, deviceId: i32, deviceFlags: crate::UnityEngine::InputSystem::InputDevice_DeviceFlags) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "AddDevice";
            inst fn AddDevice_InternedString_i32_Il2CppString_InputDeviceDescription_InputDevice_DeviceFlags_InternedString2(layout: crate::UnityEngine::InputSystem::Utilities::InternedString, deviceId: i32, deviceName: __il::Gc<__il::Il2CppString>, deviceDescription: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription, deviceFlags: crate::UnityEngine::InputSystem::InputDevice_DeviceFlags, variants: crate::UnityEngine::InputSystem::Utilities::InternedString) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "AddDevice";
            inst fn AddDevice_Type_Il2CppString0(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "AddDevice";
            inst fn AddStateChangeMonitor(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>, monitorIndex: i64, groupIndex: u32);
            inst fn AddStateChangeMonitorTimeout(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>, _cordl_time: f64, monitorIndex: i64, timerIndex: i32);
            inst fn ApplyActions();
            inst fn ApplySettings();
            inst fn AreMaximumEventBytesPerUpdateExceeded(totalEventBytesProcessed: u32) -> bool;
            inst fn AssignUniqueDeviceId(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn CheckAllDevicesOptimizedControlsHaveValidState();
            inst fn Destroy();
            inst fn DontMakeCurrentlyUpdatingDeviceCurrent();
            inst fn EnableOrDisableDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, enable: bool, scope: crate::UnityEngine::InputSystem::InputManager_DeviceDisableScope);
            inst fn ExecuteGlobalCommand<TCommand>(command: __il::ByRefMut<TCommand>) -> i64;
            inst fn FindOrRegisterDeviceLayoutForType(_cordl_type: __il::Gc<crate::System::Type>) -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn FireStateChangeNotifications_0() = "FireStateChangeNotifications";
            inst fn FireStateChangeNotifications_i32_f64_Il2CppObject1(deviceIndex: i32, internalTime: f64, eventPtr: __il::Gc<__il::Il2CppObject>) = "FireStateChangeNotifications";
            inst fn FlipBuffersForDeviceIfNecessary(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) -> bool;
            inst fn FlushDisconnectedDevices();
            inst fn GetControls<TControl>(path: __il::Gc<__il::Il2CppString>, controls: __il::ByRefMut<crate::UnityEngine::InputSystem::InputControlList_1<TControl>>) -> i32;
            inst fn GetDevice(nameOrLayout: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn GetUnsupportedDevices(descriptions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>>) -> i32;
            inst fn HasDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            inst fn Initialize(runtime: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputRuntime>, settings: __il::Gc<crate::UnityEngine::InputSystem::InputSettings>);
            inst fn InitializeActions();
            inst fn InitializeData();
            inst fn InitializeDefaultState(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn InitializeDeviceState(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn InstallBeforeUpdateHookIfNecessary();
            inst fn InstallGlobals();
            inst fn InstallRuntime(runtime: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputRuntime>);
            inst fn InvokeAfterUpdateCallback(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType);
            inst fn IsControlOrChildUsingLayoutRecursive(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, layout: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool;
            inst fn IsControlUsingLayout(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, layout: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool;
            inst fn IsDeviceLayoutMarkedAsSupportedInSettings(layoutName: crate::UnityEngine::InputSystem::Utilities::InternedString) -> bool;
            inst fn ListControlLayouts(basedOn: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn MakeDeviceNameUnique(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn MakeEscapedJsonString(theString: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::InputSystem::Utilities::JsonParser_JsonString;
            inst fn MakeStringWithEventsProcessedByDevice() -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn NotifyUsageChanged(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn OnBeforeUpdate(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType);
            inst fn OnFocusChanged(focus: bool);
            inst fn OnNativeDeviceDiscovered(deviceId: i32, deviceDescriptor: __il::Gc<__il::Il2CppString>);
            inst fn OnUpdate(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, eventBuffer: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputEventBuffer>);
            inst fn PerformLayoutPostRegistration(layoutName: crate::UnityEngine::InputSystem::Utilities::InternedString, baseLayouts: crate::UnityEngine::InputSystem::Utilities::InlinedArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>, isReplacement: bool, isKnownToBeDeviceLayout: bool, isOverride: bool);
            inst fn ProcessStateChangeMonitorTimeouts();
            inst fn ProcessStateChangeMonitors(deviceIndex: i32, newStateFromEvent: __il::Gc<__il::Il2CppObject>, oldStateOfDevice: __il::Gc<__il::Il2CppObject>, newStateSizeInBytes: u32, newStateOffsetInBytes: u32) -> bool;
            inst fn QueueEvent_ByRefMut2<TEvent>(inputEvent: __il::ByRefMut<TEvent>) = "QueueEvent";
            inst fn QueueEvent_Il2CppObject0(eventPtr: __il::Gc<__il::Il2CppObject>) = "QueueEvent";
            inst fn QueueEvent_InputEventPtr1(ptr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) = "QueueEvent";
            inst fn ReallocateStateBuffers();
            inst fn RecreateDevice(oldDevice: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, newLayout: crate::UnityEngine::InputSystem::Utilities::InternedString);
            inst fn RecreateDevicesUsingLayout(layout: crate::UnityEngine::InputSystem::Utilities::InternedString, isKnownToBeDeviceLayout: bool);
            inst fn RecreateDevicesUsingLayoutWithInferiorMatch(deviceMatcher: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher);
            inst fn RegisterControlLayoutBuilder(method: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout>>>, name: __il::Gc<__il::Il2CppString>, baseLayout: __il::Gc<__il::Il2CppString>);
            inst fn RegisterControlLayoutMatcher_Il2CppString0(layoutName: __il::Gc<__il::Il2CppString>, matcher: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher) = "RegisterControlLayoutMatcher";
            inst fn RegisterControlLayoutMatcher_Type1(_cordl_type: __il::Gc<crate::System::Type>, matcher: crate::UnityEngine::InputSystem::Layouts::InputDeviceMatcher) = "RegisterControlLayoutMatcher";
            inst fn RegisterControlLayout_Il2CppString__cordl_bool1(json: __il::Gc<__il::Il2CppString>, name: __il::Gc<__il::Il2CppString>, isOverride: bool) = "RegisterControlLayout";
            inst fn RegisterControlLayout_Type0(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) = "RegisterControlLayout";
            inst fn RegisterCustomTypes_1() -> bool = "RegisterCustomTypes";
            static fn RegisterCustomTypes_Il2CppArray0(types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = "RegisterCustomTypes";
            inst fn RegisterPrecompiledLayout<TDevice>(metadata: __il::Gc<__il::Il2CppString>);
            inst fn RemoveControlLayout(name: __il::Gc<__il::Il2CppString>);
            inst fn RemoveDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, keepOnListOfAvailableDevices: bool);
            inst fn RemoveDeviceUsage(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, usage: crate::UnityEngine::InputSystem::Utilities::InternedString);
            inst fn RemoveStateChangeMonitor(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>, monitorIndex: i64);
            inst fn RemoveStateChangeMonitorTimeout(monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>, monitorIndex: i64, timerIndex: i32);
            inst fn RemoveStateChangeMonitors(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            static fn ResetControlPathsRecursive(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>);
            inst fn ResetCurrentProcessedEventBytesForDevices();
            inst fn ResetDevice(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, alsoResetDontResetControls: bool, issueResetCommand: crate::System::Nullable_1<bool>);
            inst fn RestoreDevicesAfterDomainReloadIfNecessary();
            inst fn SetDeviceUsage(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, usage: crate::UnityEngine::InputSystem::Utilities::InternedString);
            inst fn ShouldExitEarlyFromEventProcessing(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) -> bool;
            inst fn ShouldFlushEventBuffer() -> bool;
            inst fn ShouldRunDeviceInBackground(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) -> bool;
            inst fn ShouldRunUpdate(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) -> bool;
            inst fn SignalStateChangeMonitor(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>);
            inst fn SortStateChangeMonitorsIfNecessary(deviceIndex: i32);
            inst fn TryFindMatchingControlLayout(deviceDescription: __il::ByRefMut<crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription>, deviceId: i32) -> crate::UnityEngine::InputSystem::Utilities::InternedString;
            inst fn TryGetDeviceById(id: i32) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn TryGetDevice_Il2CppString0(nameOrLayout: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "TryGetDevice";
            inst fn TryGetDevice_Type1(layoutType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice> = "TryGetDevice";
            inst fn TryLoadControlLayout_InternedString1(name: crate::UnityEngine::InputSystem::Utilities::InternedString) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout> = "TryLoadControlLayout";
            inst fn TryLoadControlLayout_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputControlLayout> = "TryLoadControlLayout";
            inst fn TryMatchDisconnectedDevice(deviceDescriptor: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn UninstallGlobals();
            inst fn UpdateState_Il2CppObject_InputUpdateType0(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, eventPtr: __il::Gc<__il::Il2CppObject>, updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) -> bool = "UpdateState";
            inst fn UpdateState_InputUpdateType_Il2CppObject_u32_u32_f64_InputEventPtr1(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>, updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, statePtr: __il::Gc<__il::Il2CppObject>, stateOffsetInDevice: u32, stateSize: u32, internalTime: f64, eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr) -> bool = "UpdateState";
            inst fn Update_0() = "Update";
            inst fn Update_InputUpdateType1(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType) = "Update";
            inst fn WarnAboutDevicesFailingToRecreateAfterDomainReload();
            inst fn WriteStateChange(buffers: crate::UnityEngine::InputSystem::LowLevel::InputStateBuffers_DoubleBuffers, deviceIndex: i32, deviceStateBlock: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputStateBlock>, stateOffsetInDevice: u32, statePtr: __il::Gc<__il::Il2CppObject>, stateSizeInBytes: u32, flippedBuffers: bool);
            inst fn _TryFindMatchingControlLayout_b__97_0(commandRef: __il::ByRefMut<crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand>) -> i64 = "<TryFindMatchingControlLayout>b__97_0";
            inst fn _ctor() = ".ctor";
            inst fn add_onActionsChange(value: __il::Gc<crate::System::Action>);
            inst fn add_onAfterUpdate(value: __il::Gc<crate::System::Action>);
            inst fn add_onBeforeUpdate(value: __il::Gc<crate::System::Action>);
            inst fn add_onDeviceChange(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::InputDeviceChange>>);
            inst fn add_onDeviceCommand(value: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommandDelegate>);
            inst fn add_onDeviceStateChange(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>);
            inst fn add_onEvent(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>);
            inst fn add_onFindControlLayoutForDevice(value: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputDeviceFindControlLayoutDelegate>);
            inst fn add_onLayoutChange(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::InputSystem::InputControlLayoutChange>>);
            inst fn add_onSettingsChange(value: __il::Gc<crate::System::Action>);
            inst fn get_actions() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>;
            inst fn get_composites() -> crate::UnityEngine::InputSystem::Utilities::TypeTable;
            inst fn get_defaultUpdateType() -> crate::UnityEngine::InputSystem::LowLevel::InputUpdateType;
            inst fn get_devices() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>>;
            inst fn get_gameHasFocus() -> bool;
            inst fn get_gameIsPlaying() -> bool;
            inst fn get_gameShouldGetInputRegardlessOfFocus() -> bool;
            inst fn get_inputEventHandledPolicy() -> crate::UnityEngine::InputSystem::LowLevel::InputEventHandledPolicy;
            inst fn get_interactions() -> crate::UnityEngine::InputSystem::Utilities::TypeTable;
            inst fn get_isProcessingEvents() -> bool;
            inst fn get_metrics() -> crate::UnityEngine::InputSystem::LowLevel::InputMetrics;
            inst fn get_optimizedControlsFeatureEnabled() -> bool;
            inst fn get_paranoidReadValueCachingChecksEnabled() -> bool;
            inst fn get_pollingFrequency() -> f32;
            inst fn get_processors() -> crate::UnityEngine::InputSystem::Utilities::TypeTable;
            inst fn get_readValueCachingFeatureEnabled() -> bool;
            inst fn get_scrollDeltaBehavior() -> crate::UnityEngine::InputSystem::InputSettings_ScrollDeltaBehavior;
            inst fn get_settings() -> __il::Gc<crate::UnityEngine::InputSystem::InputSettings>;
            inst fn get_updateMask() -> crate::UnityEngine::InputSystem::LowLevel::InputUpdateType;
            inst fn remove_onActionsChange(value: __il::Gc<crate::System::Action>);
            inst fn remove_onAfterUpdate(value: __il::Gc<crate::System::Action>);
            inst fn remove_onBeforeUpdate(value: __il::Gc<crate::System::Action>);
            inst fn remove_onDeviceChange(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::InputDeviceChange>>);
            inst fn remove_onDeviceCommand(value: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommandDelegate>);
            inst fn remove_onDeviceStateChange(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputDevice>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr>>);
            inst fn remove_onEvent(value: __il::Gc<crate::System::Action_2<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>);
            inst fn remove_onFindControlLayoutForDevice(value: __il::Gc<crate::UnityEngine::InputSystem::Layouts::InputDeviceFindControlLayoutDelegate>);
            inst fn remove_onLayoutChange(value: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, crate::UnityEngine::InputSystem::InputControlLayoutChange>>);
            inst fn remove_onSettingsChange(value: __il::Gc<crate::System::Action>);
            inst fn set_actions(value: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>);
            inst fn set_inputEventHandledPolicy(value: crate::UnityEngine::InputSystem::LowLevel::InputEventHandledPolicy);
            inst fn set_optimizedControlsFeatureEnabled(value: bool);
            inst fn set_paranoidReadValueCachingChecksEnabled(value: bool);
            inst fn set_pollingFrequency(value: f32);
            inst fn set_readValueCachingFeatureEnabled(value: bool);
            inst fn set_scrollDeltaBehavior(value: crate::UnityEngine::InputSystem::InputSettings_ScrollDeltaBehavior);
            inst fn set_settings(value: __il::Gc<crate::UnityEngine::InputSystem::InputSettings>);
            inst fn set_updateMask(value: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputManager+AvailableDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputManager/AvailableDevice", feature = "UnityEngine+InputSystem+InputManager+AvailableDevice")]
    struct InputManager_AvailableDevice {
        fields {
            pub description: crate::UnityEngine::InputSystem::Layouts::InputDeviceDescription,
            pub deviceId: i32,
            pub isNative: bool,
            pub isRemoved: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputManager+DeviceDisableScope")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputManager/DeviceDisableScope")]
    enum InputManager_DeviceDisableScope: i32 {
        Everywhere = 0i32,
        InFrontendOnly = 1i32,
        TemporaryWhilePlayerIsInBackground = 2i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputManager+StateChangeMonitorListener")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputManager/StateChangeMonitorListener", feature = "UnityEngine+InputSystem+InputManager+StateChangeMonitorListener")]
    struct InputManager_StateChangeMonitorListener {
        fields {
            pub control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>,
            pub monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>,
            pub monitorIndex: i64,
            pub groupIndex: u32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputManager+StateChangeMonitorTimeout")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputManager/StateChangeMonitorTimeout", feature = "UnityEngine+InputSystem+InputManager+StateChangeMonitorTimeout")]
    struct InputManager_StateChangeMonitorTimeout {
        fields {
            pub control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>,
            pub _cordl_time: f64,
            pub monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>,
            pub monitorIndex: i64,
            pub timerIndex: i32,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputManager+StateChangeMonitorsForDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputManager/StateChangeMonitorsForDevice", feature = "UnityEngine+InputSystem+InputManager+StateChangeMonitorsForDevice")]
    struct InputManager_StateChangeMonitorsForDevice {
        fields {
            pub memoryRegions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Utilities::MemoryHelpers_BitRegion>>,
            pub listeners: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputManager_StateChangeMonitorListener>>,
            pub signalled: crate::UnityEngine::InputSystem::DynamicBitfield,
            pub needToUpdateOrderingOfMonitors: bool,
            pub needToCompactArrays: bool,
        }
        methods {
            inst fn Add(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>, monitorIndex: i64, groupIndex: u32);
            inst fn Clear();
            inst fn CompactArrays();
            inst fn Remove(monitor: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::IInputStateChangeMonitor>, monitorIndex: i64, deferRemoval: bool);
            inst fn RemoveAt(i: i32);
            inst fn SortMonitorsByIndex();
            inst fn get_count() -> i32;
        }
    }
}
