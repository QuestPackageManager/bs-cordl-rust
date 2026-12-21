use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+OpAssignMethodConversionBinaryExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "OpAssignMethodConversionBinaryExpression", feature = "System+Linq+Expressions+OpAssignMethodConversionBinaryExpression")]
    class OpAssignMethodConversionBinaryExpression: crate::System::Linq::Expressions::MethodBinaryExpression {
        fields {
            pub _conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>,
        }
        methods {
            virtual(11) fn GetConversion() -> __il::Gc<crate::System::Linq::Expressions::LambdaExpression>;
            ctor fn New(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>);
            inst fn _ctor(nodeType: crate::System::Linq::Expressions::ExpressionType, left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, _cordl_type: __il::Gc<crate::System::Type>, method: __il::Gc<crate::System::Reflection::MethodInfo>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) = ".ctor";
        }
    }
}
