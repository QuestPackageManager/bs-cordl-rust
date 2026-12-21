use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+MethodBinaryExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "MethodBinaryExpression", feature = "System+Linq+Expressions+MethodBinaryExpression")]
    class MethodBinaryExpression: crate::System::Linq::Expressions::SimpleBinaryExpression {
        fields {
            pub _method: __il::Gc<crate::System::Reflection::MethodInfo>,
        }
        methods {
            virtual(10) fn GetMethod() -> __il::Gc<crate::System::Reflection::MethodInfo>;
            ctor fn New(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>);
            inst fn _ctor(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
        }
    }
}
