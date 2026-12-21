use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+SwitchExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "SwitchExpression", feature = "System+Linq+Expressions+SwitchExpression")]
    class SwitchExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _SwitchValue_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _Cases_k__BackingField: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::SwitchCase>>>,
            pub _DefaultBody_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
            pub _Comparison_k__BackingField: __il::Gc<crate::System::Reflection::MethodInfo>,
        }
        methods {
            inst fn get_Cases() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<__il::Gc<crate::System::Linq::Expressions::SwitchCase>>>;
            inst fn get_Comparison() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn get_DefaultBody() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_SwitchValue() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
        }
    }
}
