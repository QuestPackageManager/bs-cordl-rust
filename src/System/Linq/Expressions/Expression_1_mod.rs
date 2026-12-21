use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Expression_1")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "Expression`1", feature = "System+Linq+Expressions+Expression_1")]
    class Expression_1<TDelegate>: crate::System::Linq::Expressions::LambdaExpression {
        methods {
            virtual(9) fn Accept(visitor: __il::Gc<crate::System::Linq::Expressions::ExpressionVisitor>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn Compile_0() -> TDelegate = "Compile";
            inst fn Compile__cordl_bool1(preferInterpretation: bool) -> TDelegate = "Compile";
            ctor fn New(body: __il::Gc<crate::System::Linq::Expressions::Expression>);
            virtual(18) fn Rewrite(body: __il::Gc<crate::System::Linq::Expressions::Expression>, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>>>) -> __il::Gc<crate::System::Linq::Expressions::Expression_1<TDelegate>>;
            inst fn _ctor(body: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            virtual(13) fn get_PublicType() -> __il::Gc<crate::System::Type>;
            inst fn get_TypeCore() -> __il::Gc<crate::System::Type>;
        }
    }
}
