use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+FullExpression_1")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "FullExpression`1", feature = "System+Linq+Expressions+FullExpression_1")]
    class FullExpression_1<TDelegate>: crate::System::Linq::Expressions::ExpressionN_1<TDelegate> {
        fields {
            pub _NameCore_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _TailCallCore_k__BackingField: bool,
        }
        methods {
            ctor fn New(body: __il::Gc<crate::System::Linq::Expressions::Expression>, name: __il::Gc<__il::Il2CppString>, tailCall: bool, parameters: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>);
            inst fn _ctor(body: __il::Gc<crate::System::Linq::Expressions::Expression>, name: __il::Gc<__il::Il2CppString>, tailCall: bool, parameters: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) = ".ctor";
            virtual(14) fn get_NameCore() -> __il::Gc<__il::Il2CppString>;
            virtual(15) fn get_TailCallCore() -> bool;
        }
    }
}
