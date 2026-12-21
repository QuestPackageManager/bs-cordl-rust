use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionRebindingExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionRebindingExtensions", feature = "UnityEngine+InputSystem+InputActionRebindingExtensions")]
    class InputActionRebindingExtensions: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+DeferBindingResolutionWrapper")]
            pub DeferBindingResolutionWrapper = crate::UnityEngine::InputSystem::InputActionRebindingExtensions_DeferBindingResolutionWrapper;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+Parameter")]
            pub Parameter = crate::UnityEngine::InputSystem::InputActionRebindingExtensions_Parameter;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+ParameterEnumerable")]
            pub ParameterEnumerable = crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterEnumerable;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+ParameterEnumerator")]
            pub ParameterEnumerator = crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterEnumerator;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+ParameterOverride")]
            pub ParameterOverride = crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride;
            #[cfg(feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+RebindingOperation")]
            pub RebindingOperation = crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation;
        }
        methods {
            static fn AddBindingOverrideJsonTo(actions: __il::Gc<crate::UnityEngine::InputSystem::IInputActionCollection2>, binding: crate::UnityEngine::InputSystem::InputBinding, list: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::InputSystem::InputActionMap_BindingOverrideJson>>, action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>);
            static fn ApplyBindingOverride_InputActionMap_InputBinding4(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, bindingOverride: crate::UnityEngine::InputSystem::InputBinding) -> i32 = "ApplyBindingOverride";
            static fn ApplyBindingOverride_InputActionMap_i32_InputBinding5(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, bindingIndex: i32, bindingOverride: crate::UnityEngine::InputSystem::InputBinding) = "ApplyBindingOverride";
            static fn ApplyBindingOverride_InputAction_Il2CppString_Il2CppString_Il2CppString0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, newPath: __il::Gc<__il::Il2CppString>, group: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>) = "ApplyBindingOverride";
            static fn ApplyBindingOverride_InputAction_InputBinding1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, bindingOverride: crate::UnityEngine::InputSystem::InputBinding) = "ApplyBindingOverride";
            static fn ApplyBindingOverride_InputAction_i32_Il2CppString3(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, bindingIndex: i32, path: __il::Gc<__il::Il2CppString>) = "ApplyBindingOverride";
            static fn ApplyBindingOverride_InputAction_i32_InputBinding2(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, bindingIndex: i32, bindingOverride: crate::UnityEngine::InputSystem::InputBinding) = "ApplyBindingOverride";
            static fn ApplyBindingOverrides(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, overrides: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputBinding>>);
            static fn ApplyBindingOverridesOnMatchingControls_InputAction0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> i32 = "ApplyBindingOverridesOnMatchingControls";
            static fn ApplyBindingOverridesOnMatchingControls_InputActionMap1(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> i32 = "ApplyBindingOverridesOnMatchingControls";
            static fn ApplyParameterOverride_InputActionAsset_Expression_1_TValue_InputBinding2<TObject, TValue>(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, expr: __il::Gc<crate::System::Linq::Expressions::Expression_1<__il::Gc<crate::System::Func_2<TObject, TValue>>>>, value: TValue, bindingMask: crate::UnityEngine::InputSystem::InputBinding) = "ApplyParameterOverride";
            static fn ApplyParameterOverride_InputActionAsset_Il2CppString_PrimitiveValue_InputBinding4(asset: __il::Gc<crate::UnityEngine::InputSystem::InputActionAsset>, name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue, bindingMask: crate::UnityEngine::InputSystem::InputBinding) = "ApplyParameterOverride";
            static fn ApplyParameterOverride_InputActionMap_Expression_1_TValue_InputBinding1<TObject, TValue>(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, expr: __il::Gc<crate::System::Linq::Expressions::Expression_1<__il::Gc<crate::System::Func_2<TObject, TValue>>>>, value: TValue, bindingMask: crate::UnityEngine::InputSystem::InputBinding) = "ApplyParameterOverride";
            static fn ApplyParameterOverride_InputActionMap_Il2CppString_PrimitiveValue_InputBinding3(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue, bindingMask: crate::UnityEngine::InputSystem::InputBinding) = "ApplyParameterOverride";
            static fn ApplyParameterOverride_InputActionState_i32_ByRefMut_ByRefMut_InputActionRebindingExtensions_ParameterOverride7(state: __il::Gc<crate::UnityEngine::InputSystem::InputActionState>, mapIndex: i32, parameterOverrides: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride>>>, parameterOverridesCount: __il::ByRefMut<i32>, parameterOverride: crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride) = "ApplyParameterOverride";
            static fn ApplyParameterOverride_InputAction_Expression_1_TValue_InputBinding0<TObject, TValue>(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, expr: __il::Gc<crate::System::Linq::Expressions::Expression_1<__il::Gc<crate::System::Func_2<TObject, TValue>>>>, value: TValue, bindingMask: crate::UnityEngine::InputSystem::InputBinding) = "ApplyParameterOverride";
            static fn ApplyParameterOverride_InputAction_Il2CppString_PrimitiveValue_InputBinding5(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue, bindingMask: crate::UnityEngine::InputSystem::InputBinding) = "ApplyParameterOverride";
            static fn ApplyParameterOverride_InputAction_Il2CppString_PrimitiveValue_i32_6(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, name: __il::Gc<__il::Il2CppString>, value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue, bindingIndex: i32) = "ApplyParameterOverride";
            static fn DeferBindingResolution() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_DeferBindingResolutionWrapper>;
            static fn ExtractParameterOverride<TObject, TValue>(expr: __il::Gc<crate::System::Linq::Expressions::Expression_1<__il::Gc<crate::System::Func_2<TObject, TValue>>>>, bindingMask: crate::UnityEngine::InputSystem::InputBinding, value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue) -> crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride;
            static fn GetBindingDisplayString_InputBinding_DisplayStringOptions_Il2CppString0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, options: crate::UnityEngine::InputSystem::InputBinding_DisplayStringOptions, group: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetBindingDisplayString";
            static fn GetBindingDisplayString_InputBinding_InputBinding_DisplayStringOptions1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, bindingMask: crate::UnityEngine::InputSystem::InputBinding, options: crate::UnityEngine::InputSystem::InputBinding_DisplayStringOptions) -> __il::Gc<__il::Il2CppString> = "GetBindingDisplayString";
            static fn GetBindingDisplayString_i32_ByRefMut_ByRefMut_InputBinding_DisplayStringOptions3(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, bindingIndex: i32, deviceLayoutName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, controlPath: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, options: crate::UnityEngine::InputSystem::InputBinding_DisplayStringOptions) -> __il::Gc<__il::Il2CppString> = "GetBindingDisplayString";
            static fn GetBindingDisplayString_i32_InputBinding_DisplayStringOptions2(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, bindingIndex: i32, options: crate::UnityEngine::InputSystem::InputBinding_DisplayStringOptions) -> __il::Gc<__il::Il2CppString> = "GetBindingDisplayString";
            static fn GetBindingForControl(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>;
            static fn GetBindingIndexForControl(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> i32;
            static fn GetBindingIndex_InputActionMap_InputBinding1(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, bindingMask: crate::UnityEngine::InputSystem::InputBinding) -> i32 = "GetBindingIndex";
            static fn GetBindingIndex_InputAction_Il2CppString_Il2CppString2(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, group: __il::Gc<__il::Il2CppString>, path: __il::Gc<__il::Il2CppString>) -> i32 = "GetBindingIndex";
            static fn GetBindingIndex_InputAction_InputBinding0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, bindingMask: crate::UnityEngine::InputSystem::InputBinding) -> i32 = "GetBindingIndex";
            static fn GetParameterValue_Expression_1_InputBinding3<TObject, TValue>(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, expr: __il::Gc<crate::System::Linq::Expressions::Expression_1<__il::Gc<crate::System::Func_2<TObject, TValue>>>>, bindingMask: crate::UnityEngine::InputSystem::InputBinding) -> crate::System::Nullable_1<TValue> = "GetParameterValue";
            static fn GetParameterValue_Il2CppString_InputBinding0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, name: __il::Gc<__il::Il2CppString>, bindingMask: crate::UnityEngine::InputSystem::InputBinding) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::PrimitiveValue> = "GetParameterValue";
            static fn GetParameterValue_Il2CppString_i32_2(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, name: __il::Gc<__il::Il2CppString>, bindingIndex: i32) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::PrimitiveValue> = "GetParameterValue";
            static fn GetParameterValue_InputActionRebindingExtensions_ParameterOverride1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, parameterOverride: crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::Utilities::PrimitiveValue> = "GetParameterValue";
            static fn LoadBindingOverridesFromJsonInternal(actions: __il::Gc<crate::UnityEngine::InputSystem::IInputActionCollection2>, json: __il::Gc<__il::Il2CppString>);
            static fn LoadBindingOverridesFromJson_IInputActionCollection2_0(actions: __il::Gc<crate::UnityEngine::InputSystem::IInputActionCollection2>, json: __il::Gc<__il::Il2CppString>, removeExisting: bool) = "LoadBindingOverridesFromJson";
            static fn LoadBindingOverridesFromJson_InputAction1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, json: __il::Gc<__il::Il2CppString>, removeExisting: bool) = "LoadBindingOverridesFromJson";
            static fn PerformInteractiveRebinding(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, bindingIndex: i32) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            static fn RemoveAllBindingOverrides_IInputActionCollection2_0(actions: __il::Gc<crate::UnityEngine::InputSystem::IInputActionCollection2>) = "RemoveAllBindingOverrides";
            static fn RemoveAllBindingOverrides_InputAction1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) = "RemoveAllBindingOverrides";
            static fn RemoveBindingOverride_InputActionMap_InputBinding2(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, bindingMask: crate::UnityEngine::InputSystem::InputBinding) = "RemoveBindingOverride";
            static fn RemoveBindingOverride_InputAction_InputBinding1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, bindingMask: crate::UnityEngine::InputSystem::InputBinding) = "RemoveBindingOverride";
            static fn RemoveBindingOverride_InputAction_i32_0(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>, bindingIndex: i32) = "RemoveBindingOverride";
            static fn RemoveBindingOverrides(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, overrides: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputBinding>>);
            static fn SaveBindingOverridesAsJson_IInputActionCollection2_0(actions: __il::Gc<crate::UnityEngine::InputSystem::IInputActionCollection2>) -> __il::Gc<__il::Il2CppString> = "SaveBindingOverridesAsJson";
            static fn SaveBindingOverridesAsJson_InputAction1(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> __il::Gc<__il::Il2CppString> = "SaveBindingOverridesAsJson";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputActionRebindingExtensions+DeferBindingResolutionWrapper"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionRebindingExtensions/DeferBindingResolutionWrapper", feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+DeferBindingResolutionWrapper")]
    class InputActionRebindingExtensions_DeferBindingResolutionWrapper: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        methods {
            inst fn Acquire();
            inst fn Dispose();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+InputActionRebindingExtensions+Parameter")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionRebindingExtensions/Parameter", feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+Parameter")]
    struct InputActionRebindingExtensions_Parameter {
        fields {
            pub instance: __il::Gc<__il::Il2CppObject>,
            pub field: __il::Gc<crate::System::Reflection::FieldInfo>,
            pub bindingIndex: i32,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputActionRebindingExtensions+ParameterEnumerable"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionRebindingExtensions/ParameterEnumerable", feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+ParameterEnumerable")]
    struct InputActionRebindingExtensions_ParameterEnumerable {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_Parameter>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_State: __il::Gc<crate::UnityEngine::InputSystem::InputActionState>,
            pub m_Parameter: crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride,
            pub m_MapIndex: i32,
        }
        methods {
            inst fn GetEnumerator() -> crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterEnumerator;
            inst fn System_Collections_Generic_IEnumerable_UnityEngine_InputSystem_InputActionRebindingExtensions_Parameter__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_Parameter>> = "System.Collections.Generic.IEnumerable<UnityEngine.InputSystem.InputActionRebindingExtensions.Parameter>.GetEnumerator";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(state: __il::Gc<crate::UnityEngine::InputSystem::InputActionState>, parameter: crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride, mapIndex: i32) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputActionRebindingExtensions+ParameterEnumerator"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionRebindingExtensions/ParameterEnumerator", feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+ParameterEnumerator")]
    struct InputActionRebindingExtensions_ParameterEnumerator {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_Parameter>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_State: __il::Gc<crate::UnityEngine::InputSystem::InputActionState>,
            pub m_MapIndex: i32,
            pub m_BindingCurrentIndex: i32,
            pub m_BindingEndIndex: i32,
            pub m_InteractionCurrentIndex: i32,
            pub m_InteractionEndIndex: i32,
            pub m_ProcessorCurrentIndex: i32,
            pub m_ProcessorEndIndex: i32,
            pub m_BindingMask: crate::UnityEngine::InputSystem::InputBinding,
            pub m_ObjectType: __il::Gc<crate::System::Type>,
            pub m_ParameterName: __il::Gc<__il::Il2CppString>,
            pub m_MayBeInteraction: bool,
            pub m_MayBeProcessor: bool,
            pub m_MayBeComposite: bool,
            pub m_CurrentBindingIsComposite: bool,
            pub m_CurrentObject: __il::Gc<__il::Il2CppObject>,
            pub m_CurrentParameter: __il::Gc<crate::System::Reflection::FieldInfo>,
        }
        methods {
            inst fn Dispose();
            inst fn FindParameter(instance: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn MoveNext() -> bool;
            inst fn MoveToNextBinding() -> bool;
            inst fn MoveToNextInteraction() -> bool;
            inst fn MoveToNextProcessor() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(state: __il::Gc<crate::UnityEngine::InputSystem::InputActionState>, parameter: crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride, mapIndex: i32) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::InputSystem::InputActionRebindingExtensions_Parameter;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputActionRebindingExtensions+ParameterOverride"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionRebindingExtensions/ParameterOverride", feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+ParameterOverride")]
    struct InputActionRebindingExtensions_ParameterOverride {
        fields {
            pub objectRegistrationName: __il::Gc<__il::Il2CppString>,
            pub parameter: __il::Gc<__il::Il2CppString>,
            pub bindingMask: crate::UnityEngine::InputSystem::InputBinding,
            pub value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue,
        }
        methods {
            static fn Find_Il2CppArray_i32_ByRefMut_Il2CppString1(overrides: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride>>, overrideCount: i32, binding: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBinding>, parameterName: __il::Gc<__il::Il2CppString>, objectRegistrationName: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride> = "Find";
            static fn Find_InputActionMap_ByRefMut_Il2CppString0(actionMap: __il::Gc<crate::UnityEngine::InputSystem::InputActionMap>, binding: __il::ByRefMut<crate::UnityEngine::InputSystem::InputBinding>, parameterName: __il::Gc<__il::Il2CppString>, objectRegistrationName: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride> = "Find";
            static fn PickMoreSpecificOne(first: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride>, second: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride>) -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_ParameterOverride>;
            inst fn _ctor_Il2CppString_InputBinding_PrimitiveValue1(objectRegistrationName: __il::Gc<__il::Il2CppString>, parameterName: __il::Gc<__il::Il2CppString>, bindingMask: crate::UnityEngine::InputSystem::InputBinding, value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue) = ".ctor";
            inst fn _ctor_InputBinding_PrimitiveValue0(parameterName: __il::Gc<__il::Il2CppString>, bindingMask: crate::UnityEngine::InputSystem::InputBinding, value: crate::UnityEngine::InputSystem::Utilities::PrimitiveValue) = ".ctor";
            inst fn get_objectType() -> __il::Gc<crate::System::Type>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputActionRebindingExtensions+RebindingOperation"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionRebindingExtensions/RebindingOperation", feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+RebindingOperation")]
    class InputActionRebindingExtensions_RebindingOperation: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_ActionToRebind: __il::Gc<crate::UnityEngine::InputSystem::InputAction>,
            pub m_BindingMask: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>,
            pub m_ControlType: __il::Gc<crate::System::Type>,
            pub m_ExpectedLayout: crate::UnityEngine::InputSystem::Utilities::InternedString,
            pub m_IncludePathCount: i32,
            pub m_IncludePaths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_ExcludePathCount: i32,
            pub m_ExcludePaths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_TargetBindingIndex: i32,
            pub m_BindingGroupForNewBinding: __il::Gc<__il::Il2CppString>,
            pub m_CancelBinding: __il::Gc<__il::Il2CppString>,
            pub m_MagnitudeThreshold: f32,
            pub m_Scores: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_Magnitudes: __il::Gc<__il::Il2CppArray<f32>>,
            pub m_LastMatchTime: f64,
            pub m_StartTime: f64,
            pub m_Timeout: f32,
            pub m_WaitSecondsAfterMatch: f32,
            pub m_SavedInputEventHandledPolicy: crate::UnityEngine::InputSystem::LowLevel::InputEventHandledPolicy,
            pub m_TargetInputEventHandledPolicy: crate::UnityEngine::InputSystem::LowLevel::InputEventHandledPolicy,
            pub m_Candidates: crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>,
            pub m_OnComplete: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>>>,
            pub m_OnCancel: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>>>,
            pub m_OnPotentialMatch: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>>>,
            pub m_OnGeneratePath: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, __il::Gc<__il::Il2CppString>>>,
            pub m_OnComputeScore: __il::Gc<crate::System::Func_3<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, f32>>,
            pub m_OnApplyBinding: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>, __il::Gc<__il::Il2CppString>>>,
            pub m_OnEventDelegate: __il::Gc<crate::System::Action_2<crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, __il::Gc<crate::UnityEngine::InputSystem::InputDevice>>>,
            pub m_OnAfterUpdateDelegate: __il::Gc<crate::System::Action>,
            pub m_LayoutCache: crate::UnityEngine::InputSystem::Layouts::InputControlLayout_Cache,
            pub m_PathBuilder: __il::Gc<crate::System::Text::StringBuilder>,
            pub m_Flags: crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation_Flags,
            pub m_StartingActuations: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, f32>>,
        }
        consts {
            kDefaultMagnitudeThreshold: f32 = 0.2f32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+InputActionRebindingExtensions+RebindingOperation+Flags")]
            pub Flags = crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation_Flags;
        }
        methods {
            inst fn AddCandidate(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, score: f32, magnitude: f32);
            inst fn Cancel();
            inst fn Complete();
            inst fn Dispose();
            virtual(1) fn Finalize();
            inst fn GeneratePathForControl(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<__il::Il2CppString>;
            static fn HavePathMatch(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>, paths: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, pathCount: i32) -> bool;
            inst fn HookOnAfterUpdate();
            inst fn HookOnEvent();
            ctor fn New();
            inst fn OnAfterUpdate();
            inst fn OnApplyBinding(callback: __il::Gc<crate::System::Action_2<__il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn OnCancel_1() = "OnCancel";
            inst fn OnCancel_Action_1_0(callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>>>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation> = "OnCancel";
            inst fn OnComplete_1() = "OnComplete";
            inst fn OnComplete_Action_1_0(callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>>>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation> = "OnComplete";
            inst fn OnComputeScore(callback: __il::Gc<crate::System::Func_3<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, f32>>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn OnEvent(eventPtr: crate::UnityEngine::InputSystem::LowLevel::InputEventPtr, device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
            inst fn OnGeneratePath(callback: __il::Gc<crate::System::Func_2<__il::Gc<crate::UnityEngine::InputSystem::InputControl>, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn OnMatchWaitForAnother(seconds: f32) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn OnPotentialMatch(callback: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>>>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn RemoveCandidate(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>);
            inst fn Reset() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn ResetAfterMatchCompleted();
            inst fn SortCandidatesByScore();
            inst fn Start() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn ThrowIfRebindInProgress();
            inst fn UnhookOnAfterUpdate();
            inst fn UnhookOnEvent();
            inst fn WithAction(action: __il::Gc<crate::UnityEngine::InputSystem::InputAction>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithActionEventNotificationsBeingSuppressed(value: bool) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithBindingGroup(group: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithBindingMask(bindingMask: crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithCancelingThrough_Il2CppString0(binding: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation> = "WithCancelingThrough";
            inst fn WithCancelingThrough_InputControl1(control: __il::Gc<crate::UnityEngine::InputSystem::InputControl>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation> = "WithCancelingThrough";
            inst fn WithControlsExcluding(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithControlsHavingToMatchPath(path: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithExpectedControlType_2<TControl>() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation> = "WithExpectedControlType";
            inst fn WithExpectedControlType_Il2CppString0(layoutName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation> = "WithExpectedControlType";
            inst fn WithExpectedControlType_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation> = "WithExpectedControlType";
            inst fn WithMagnitudeHavingToBeGreaterThan(magnitude: f32) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithMatchingEventsBeingSuppressed(value: bool) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithRebindAddingNewBinding(group: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithTargetBinding(bindingIndex: i32) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithTimeout(timeInSeconds: f32) -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithoutGeneralizingPathOfSelectedControl() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn WithoutIgnoringNoisyControls() -> __il::Gc<crate::UnityEngine::InputSystem::InputActionRebindingExtensions_RebindingOperation>;
            inst fn _ctor() = ".ctor";
            inst fn get_action() -> __il::Gc<crate::UnityEngine::InputSystem::InputAction>;
            inst fn get_bindingMask() -> crate::System::Nullable_1<crate::UnityEngine::InputSystem::InputBinding>;
            inst fn get_canceled() -> bool;
            inst fn get_candidates() -> crate::UnityEngine::InputSystem::InputControlList_1<__il::Gc<crate::UnityEngine::InputSystem::InputControl>>;
            inst fn get_completed() -> bool;
            inst fn get_expectedControlType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_magnitudes() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<f32>;
            inst fn get_scores() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<f32>;
            inst fn get_selectedControl() -> __il::Gc<crate::UnityEngine::InputSystem::InputControl>;
            inst fn get_startTime() -> f64;
            inst fn get_started() -> bool;
            inst fn get_timeout() -> f32;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+InputActionRebindingExtensions+RebindingOperation+Flags"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "InputActionRebindingExtensions/RebindingOperation/Flags")]
    enum InputActionRebindingExtensions_RebindingOperation_Flags: i32 {
        AddNewBinding = 256i32,
        Canceled = 4i32,
        Completed = 2i32,
        DontGeneralizePathOfSelectedControl = 128i32,
        DontIgnoreNoisyControls = 64i32,
        OnAfterUpdateHooked = 16i32,
        OnEventHooked = 8i32,
        Started = 1i32,
        SuppressMatchingEvents = 512i32,
    }
}
