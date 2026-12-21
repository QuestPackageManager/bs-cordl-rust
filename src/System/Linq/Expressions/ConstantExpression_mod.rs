use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ConstantExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ConstantExpression", feature = "System+Linq+Expressions+ConstantExpression")]
    class ConstantExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Value_k__BackingField: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            ctor fn New(value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            virtual(5) fn get_Type() -> __il::Gc<crate::System::Type>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
