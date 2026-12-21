use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ParameterExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ParameterExpression", feature = "System+Linq+Expressions+ParameterExpression")]
    class ParameterExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(10) fn GetIsByRef() -> bool;
            static fn Make(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, isByRef: bool) -> __il::Gc<crate::System::Linq::Expressions::ParameterExpression>;
            ctor fn New(name: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_IsByRef() -> bool;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            virtual(5) fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
