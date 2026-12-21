use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleVariableResolver")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleVariableResolver", feature = "UnityEngine+UIElements+StyleVariableResolver")]
    class StyleVariableResolver: __il::Il2CppObject {
        fields {
            pub m_Matcher: __il::Gc<crate::UnityEngine::UIElements::StyleSheets::StylePropertyValueMatcher>,
            pub m_ResolvedValues: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue>>,
            pub m_ResolvedVarStack: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<__il::Il2CppString>>>,
            pub m_Property: __il::Gc<crate::UnityEngine::UIElements::StyleProperty>,
            pub m_ContextStack: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::UIElements::StyleVariableResolver_ResolveContext>>,
            pub m_CurrentContext: crate::UnityEngine::UIElements::StyleVariableResolver_ResolveContext,
            pub _variableContext_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>,
        }
        consts {
            kMaxResolves: i32 = 100i32;
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+StyleVariableResolver+ResolveContext")]
            pub ResolveContext = crate::UnityEngine::UIElements::StyleVariableResolver_ResolveContext;
            #[cfg(feature = "UnityEngine+UIElements+StyleVariableResolver+Result")]
            pub Result = crate::UnityEngine::UIElements::StyleVariableResolver_Result;
        }
        methods {
            inst fn AddValue(handle: crate::UnityEngine::UIElements::StyleValueHandle);
            inst fn Init(property: __il::Gc<crate::UnityEngine::UIElements::StyleProperty>, sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, handles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>);
            ctor fn New();
            static fn ParseVarFunction(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, handles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>, index: __il::ByRefMut<i32>, argCount: __il::ByRefMut<i32>, variableName: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            inst fn PopContext();
            inst fn PushContext(sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>, handles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>);
            inst fn ResolveFallback(index: __il::ByRefMut<i32>, appendValues: bool) -> crate::UnityEngine::UIElements::StyleVariableResolver_Result;
            inst fn ResolveVarFunction_ByRefMut0(index: __il::ByRefMut<i32>) -> bool = "ResolveVarFunction";
            inst fn ResolveVarFunction_i32_Il2CppString1(index: __il::ByRefMut<i32>, argc: i32, varName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::StyleVariableResolver_Result = "ResolveVarFunction";
            inst fn ResolveVariable(variableName: __il::Gc<__il::Il2CppString>) -> crate::UnityEngine::UIElements::StyleVariableResolver_Result;
            inst fn ValidateResolvedValues() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_currentHandles() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>;
            inst fn get_currentSheet() -> __il::Gc<crate::UnityEngine::UIElements::StyleSheet>;
            inst fn get_resolvedValues() -> __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleSheets::StylePropertyValue>>;
            inst fn get_variableContext() -> __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>;
            inst fn set_variableContext(value: __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleVariableResolver+ResolveContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleVariableResolver/ResolveContext", feature = "UnityEngine+UIElements+StyleVariableResolver+ResolveContext")]
    struct StyleVariableResolver_ResolveContext {
        fields {
            pub sheet: __il::Gc<crate::UnityEngine::UIElements::StyleSheet>,
            pub handles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIElements::StyleValueHandle>>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleVariableResolver+Result")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleVariableResolver/Result")]
    enum StyleVariableResolver_Result: i32 {
        Invalid = 1i32,
        NotFound = 2i32,
        Valid = 0i32,
    }
}
