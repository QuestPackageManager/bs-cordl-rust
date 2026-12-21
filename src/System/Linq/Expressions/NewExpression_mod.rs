use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+NewExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "NewExpression", feature = "System+Linq+Expressions+NewExpression")]
    class NewExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _arguments: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Linq::Expressions::Expression>>>,
            pub _Constructor_k__BackingField: __il::Gc<crate::System::Reflection::ConstructorInfo>,
        }
        methods {
            inst fn GetArgument(index: i32) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Constructor() -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
        }
    }
}
