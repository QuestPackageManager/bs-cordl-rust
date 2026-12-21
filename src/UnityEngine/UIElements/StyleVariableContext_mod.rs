use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleVariableContext")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleVariableContext", feature = "UnityEngine+UIElements+StyleVariableContext")]
    class StyleVariableContext: __il::Il2CppObject {
        fields {
            pub m_VariableHash: i32,
            pub m_Variables: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::StyleVariable>>,
            pub m_SortedHash: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_UnsortedHash: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
        }
        methods {
            inst fn Add(sv: crate::UnityEngine::UIElements::StyleVariable);
            inst fn AddInitialRange(other: __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>);
            inst fn Clear();
            inst fn GetVariableHash() -> i32;
            ctor fn New_0();
            ctor fn New_StyleVariableContext1(other: __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>);
            inst fn TryFindVariable(name: __il::Gc<__il::Il2CppString>, v: __il::ByRefMut<crate::UnityEngine::UIElements::StyleVariable>) -> bool;
            static fn _Add_g__ComputeOrderSensitiveHash_7_0(index: i32, arg1: __il::ByRefMut<__il::ValueTypePadding<4>>) -> i32 = "<Add>g__ComputeOrderSensitiveHash|7_0";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_StyleVariableContext1(other: __il::Gc<crate::UnityEngine::UIElements::StyleVariableContext>) = ".ctor";
        }
    }
}
