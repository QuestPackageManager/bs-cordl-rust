use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+PropertyExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "PropertyExpression", feature = "System+Linq+Expressions+PropertyExpression")]
    class PropertyExpression: crate::System::Linq::Expressions::MemberExpression {
        fields {
            pub _property: __il::Gc<crate::System::Reflection::PropertyInfo>,
        }
        methods {
            virtual(10) fn GetMember() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            ctor fn New(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, member: __il::Gc<crate::System::Reflection::PropertyInfo>);
            inst fn _ctor(expression: __il::Gc<crate::System::Linq::Expressions::Expression>, member: __il::Gc<crate::System::Reflection::PropertyInfo>) = ".ctor";
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
