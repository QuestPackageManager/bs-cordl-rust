use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MemberExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MemberExpression", feature = "System+Linq+Expressions+MemberExpression")]
    class MemberExpression: crate::System::Linq::Expressions::Expression {
        fields {
            pub _Expression_k__BackingField: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(10) fn GetMember() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            static fn Make_FieldInfo1(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, field: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::System::Linq::Expressions::FieldExpression> = "Make";
            static fn Make_PropertyInfo0(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, property: __il::Gc<crate::System::Reflection::PropertyInfo>) -> __il::Gc<crate::System::Linq::Expressions::PropertyExpression> = "Make";
            ctor fn New(expression: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn Update(expression: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::MemberExpression>;
            inst fn _ctor(expression: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            inst fn get_Expression() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Member() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
        }
    }
}
