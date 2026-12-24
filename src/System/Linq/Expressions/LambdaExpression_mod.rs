use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+LambdaExpression")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "LambdaExpression", feature = "System+Linq+Expressions+LambdaExpression")]
    class LambdaExpression: crate::System::Linq::Expressions::Expression, contract = LambdaExpression_Methods {
        implements {
            crate::System::Linq::Expressions::IParameterProvider,
        }
        fields {
            pub _body: __il::Gc<crate::System::Linq::Expressions::Expression>,
        }
        methods {
            virtual(16) fn GetParameter(index: i32) -> __il::Gc<crate::System::Linq::Expressions::ParameterExpression>;
            ctor fn New(body: __il::Gc<crate::System::Linq::Expressions::Expression>);
            inst fn System_Linq_Expressions_IParameterProvider_GetParameter(index: i32) -> __il::Gc<crate::System::Linq::Expressions::ParameterExpression> = "System.Linq.Expressions.IParameterProvider.GetParameter";
            inst fn System_Linq_Expressions_IParameterProvider_get_ParameterCount() -> i32 = "System.Linq.Expressions.IParameterProvider.get_ParameterCount";
            inst fn _ctor(body: __il::Gc<crate::System::Linq::Expressions::Expression>) = ".ctor";
            inst fn get_Body() -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(14) fn get_NameCore() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NodeType() -> crate::System::Linq::Expressions::ExpressionType;
            virtual(17) fn get_ParameterCount() -> i32;
            abstract(13) fn get_PublicType() -> __il::Gc<crate::System::Type>;
            inst fn get_ReturnType() -> __il::Gc<crate::System::Type>;
            inst fn get_TailCall() -> bool;
            virtual(15) fn get_TailCallCore() -> bool;
            inst fn get_Type() -> __il::Gc<crate::System::Type>;
            abstract(12) fn get_TypeCore() -> __il::Gc<crate::System::Type>;
        }
    }
}
