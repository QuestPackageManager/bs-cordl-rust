use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ConstantCheck")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ConstantCheck", feature = "System+Linq+Expressions+ConstantCheck")]
    class ConstantCheck: __il::Il2CppObject {
        methods {
            static fn AnalyzeTypeIs_Expression_Type1(operand: __il::Gc<crate::System::Linq::Expressions::Expression>, testType: __il::Gc<crate::System::Type>) -> crate::System::Linq::Expressions::AnalyzeTypeIsResult = "AnalyzeTypeIs";
            static fn AnalyzeTypeIs_TypeBinaryExpression0(typeIs: __il::Gc<crate::System::Linq::Expressions::TypeBinaryExpression>) -> crate::System::Linq::Expressions::AnalyzeTypeIsResult = "AnalyzeTypeIs";
        }
    }
}
