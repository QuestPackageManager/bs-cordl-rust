use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+CoalesceConversionBinaryExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "CoalesceConversionBinaryExpression", feature = "System+Linq+Expressions+CoalesceConversionBinaryExpression")]
    class CoalesceConversionBinaryExpression: crate::System::Linq::Expressions::BinaryExpression {
        fields {
            pub _conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>,
        }
        methods {
            virtual(11) fn GetConversion() -> __il::Gc<crate::System::Linq::Expressions::LambdaExpression>;
            ctor fn New(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>);
            inst fn _ctor(left: __il::Gc<crate::System::Linq::Expressions::Expression>, right: __il::Gc<crate::System::Linq::Expressions::Expression>, conversion: __il::Gc<crate::System::Linq::Expressions::LambdaExpression>) = ".ctor";
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
        }
    }
}
