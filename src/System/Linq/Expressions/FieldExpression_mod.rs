use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+FieldExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "FieldExpression", feature = "System+Linq+Expressions+FieldExpression")]
    class FieldExpression: crate::System::Linq::Expressions::MemberExpression {
        fields {
            pub _field: __il::Gc<crate::System::Reflection::FieldInfo>,
        }
        methods {
            virtual(10) fn GetMember() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            ctor fn New(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, member: __il::Gc<crate::System::Reflection::FieldInfo>);
            inst fn _ctor(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, member: __il::Gc<crate::System::Reflection::FieldInfo>) = ".ctor";
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
