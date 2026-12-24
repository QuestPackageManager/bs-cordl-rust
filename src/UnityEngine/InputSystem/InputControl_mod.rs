use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControl", feature = "UnityEngine+InputSystem+InputControl")]
    class InputControl: __il::Il2CppObject, contract = InputControl_Methods {
        fields {
            pub m_StateBlock: crate::UnityEngine::InputSystem::LowLevel::InputStateBlock,
            pub m_Name: crate::UnityEngine::InputSystem::Utilities::InternedString,
            pub m_Path: __il::Gc<__il::Il2CppString>,
            pub m_DisplayName: __il::Gc<__il::Il2CppString>,
            pub m_DisplayNameFromLayout: __il::Gc<__il::Il2CppString>,
            pub m_ShortDisplayName: __il::Gc<__il::Il2CppString>,
            pub m_ShortDisplayNameFromLayout: __il::Gc<__il::Il2CppString>,
            pub m_Layout: crate::UnityEngine::InputSystem::Utilities::InternedString,
            pub m_Variants: crate::UnityEngine::InputSystem::Utilities::InternedString,
            pub m_Device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
            pub m_Parent: __il::Gc<crate::UnityEngine::InputSystem::InputControl>,
            pub m_UsageCount: i32,
            pub m_UsageStartIndex: i32,
            pub m_AliasCount: i32,
            pub m_AliasStartIndex: i32,
            pub m_ChildCount: i32,
            pub m_ChildStartIndex: i32,
            pub m_ControlFlags: crate::UnityEngine::InputSystem::InputControl_ControlFlags,
            pub m_CachedValueIsStale: bool,
            pub m_UnprocessedCachedValueIsStale: bool,
            pub m_DefaultState: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue,
            pub m_MinValue: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue,
            pub m_MaxValue: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue,
            pub m_OptimizedControlDataType: crate::UnityEngine::InputSystem::Utilities::FourCC,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputControl+ControlFlags")]
            pub ControlFlags = crate::UnityEngine::InputSystem::InputControl_ControlFlags;
        }
        methods {
            virtual(16) fn AddProcessor(first: __il::Gc<__il::Il2CppObject>);
            inst fn ApplyParameterChanges();
            inst fn BakeOffsetIntoStateBlockRecursive(offset: u32);
            virtual(15) fn CalculateOptimizedControlDataType() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn CallFinishSetupRecursive();
            abstract(12) fn CompareValue(firstStatePtr: __il::Gc<__il::Il2CppObject>, secondStatePtr: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn DebuggerDisplay() -> __il::Gc<__il::Il2CppString>;
            inst fn EnsureOptimizationTypeHasNotChanged();
            inst fn EvaluateMagnitude_0() -> f32 = "EvaluateMagnitude";
            virtual(6) fn EvaluateMagnitude_Il2CppObject1(statePtr: __il::Gc<__il::Il2CppObject>) -> f32 = "EvaluateMagnitude";
            virtual(13) fn FinishSetup();
            inst fn GetChildControl_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl> = "GetChildControl";
            inst fn GetChildControl_Il2CppString1<TControl>(path: __il::Gc<__il::Il2CppString>) -> TControl = "GetChildControl";
            inst fn GetDeviceIndex() -> i32;
            inst fn IsValueConsideredPressed(value: f32) -> bool;
            inst fn MakeChildPath(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn MarkAsStale();
            inst fn MarkAsStaleRecursively();
            ctor fn New();
            abstract(7) fn ReadValueFromBufferAsObject(buffer: __il::Gc<__il::Il2CppObject>, bufferSize: i32) -> __il::Gc<__il::Il2CppObject>;
            abstract(8) fn ReadValueFromStateAsObject(statePtr: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            abstract(9) fn ReadValueFromStateIntoBuffer(statePtr: __il::Gc<__il::Il2CppObject>, bufferPtr: __il::Gc<__il::Il2CppObject>, bufferSize: i32);
            virtual(14) fn RefreshConfiguration();
            inst fn RefreshConfigurationIfNeeded();
            inst fn SetOptimizedControlDataType();
            inst fn SetOptimizedControlDataTypeRecursively();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetChildControl_Il2CppString0(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl> = "TryGetChildControl";
            inst fn TryGetChildControl_Il2CppString1<TControl>(path: __il::Gc<__il::Il2CppString>) -> TControl = "TryGetChildControl";
            virtual(10) fn WriteValueFromBufferIntoState(bufferPtr: __il::Gc<__il::Il2CppObject>, bufferSize: i32, statePtr: __il::Gc<__il::Il2CppObject>);
            virtual(11) fn WriteValueFromObjectIntoState(value: __il::Gc<__il::Il2CppObject>, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_Item(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn get_aliases() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>;
            inst fn get_children() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>;
            inst fn get_currentStatePtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_defaultStatePtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_device() -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn get_displayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_dontReset() -> bool;
            inst fn get_hasDefaultState() -> bool;
            inst fn get_isButton() -> bool;
            inst fn get_isConfigUpToDate() -> bool;
            inst fn get_isSetupFinished() -> bool;
            inst fn get_layout() -> __il::Gc<__il::Il2CppString>;
            inst fn get_magnitude() -> f32;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_noiseMaskPtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_noisy() -> bool;
            inst fn get_optimizedControlDataType() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_parent() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn get_path() -> __il::Gc<__il::Il2CppString>;
            inst fn get_previousFrameStatePtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_shortDisplayName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_stateBlock() -> crate::UnityEngine::InputSystem::LowLevel::InputStateBlock;
            inst fn get_stateOffsetRelativeToDeviceRoot() -> u32;
            inst fn get_synthetic() -> bool;
            inst fn get_usages() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<crate::UnityEngine::InputSystem::Utilities::InternedString>;
            inst fn get_usesStateFromOtherControl() -> bool;
            abstract(5) fn get_valueSizeInBytes() -> i32;
            abstract(4) fn get_valueType() -> __il::Gc<crate::System::Type>;
            inst fn get_variants() -> __il::Gc<__il::Il2CppString>;
            inst fn set_displayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_dontReset(value: bool);
            inst fn set_isButton(value: bool);
            inst fn set_isConfigUpToDate(value: bool);
            inst fn set_isSetupFinished(value: bool);
            inst fn set_noisy(value: bool);
            inst fn set_shortDisplayName(value: __il::Gc<__il::Il2CppString>);
            inst fn set_synthetic(value: bool);
            inst fn set_usesStateFromOtherControl(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputControl+ControlFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputControl/ControlFlags")]
    enum InputControl_ControlFlags: i32 {
        ConfigUpToDate = 1i32,
        DontReset = 16i32,
        IsButton = 8i32,
        IsNoisy = 2i32,
        IsSynthetic = 4i32,
        SetupFinished = 32i32,
        UsesStateFromOtherControl = 64i32,
    }
}
