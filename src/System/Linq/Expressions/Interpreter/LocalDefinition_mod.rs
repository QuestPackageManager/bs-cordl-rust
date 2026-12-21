use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LocalDefinition")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LocalDefinition", feature = "System+Linq+Expressions+Interpreter+LocalDefinition")]
    struct LocalDefinition {
        fields {
            pub _Index_k__BackingField: i32,
            pub _Parameter_k__BackingField: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor(localIndex: i32, parameter: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>) = ".ctor";
            inst fn get_Index() -> i32;
            inst fn get_Parameter() -> __il::Gc<crate::System::Linq::Expressions::ParameterExpression>;
        }
    }
}
