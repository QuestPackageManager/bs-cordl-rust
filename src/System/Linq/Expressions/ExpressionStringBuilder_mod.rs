use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+ExpressionStringBuilder")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions", "ExpressionStringBuilder", feature = "System+Linq+Expressions+ExpressionStringBuilder")]
    class ExpressionStringBuilder: crate::System::Linq::Expressions::ExpressionVisitor {
        fields {
            pub _out: __il::Gc<crate::System::Text::StringBuilder>,
            pub _ids: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppObject>, i32>>,
        }
        methods {
            static fn CatchBlockToString(node: __il::Gc<crate::System::Linq::Expressions::CatchBlock>) -> __il::Gc<__il::Il2CppString>;
            inst fn DumpLabel(target: __il::Gc<crate::System::Linq::Expressions::LabelTarget>);
            static fn ExpressionToString(node: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetId(o: __il::Gc<__il::Il2CppObject>) -> i32;
            inst fn GetLabelId(label: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) -> i32;
            inst fn GetParamId(p: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>) -> i32;
            static fn IsBool(node: __il::Gc<crate::System::Linq::Expressions::Expression>) -> bool;
            ctor fn New();
            inst fn OutMember(instance: __il::Gc<crate::System::Linq::Expressions::Expression>, member: __il::Gc<crate::System::Reflection::MemberInfo>);
            inst fn Out_Il2CppChar1(c: __il::Il2CppChar) = "Out";
            inst fn Out_Il2CppString0(s: __il::Gc<__il::Il2CppString>) = "Out";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn VisitBinary(node: __il::Gc<crate::System::Linq::Expressions::BinaryExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(6) fn VisitBlock(node: __il::Gc<crate::System::Linq::Expressions::BlockExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(22) fn VisitCatchBlock(node: __il::Gc<crate::System::Linq::Expressions::CatchBlock>) -> __il::Gc<crate::System::Linq::Expressions::CatchBlock>;
            virtual(7) fn VisitConditional(node: __il::Gc<crate::System::Linq::Expressions::ConditionalExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(8) fn VisitConstant(node: __il::Gc<crate::System::Linq::Expressions::ConstantExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(9) fn VisitDefault(node: __il::Gc<crate::System::Linq::Expressions::DefaultExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn VisitExpressions_Il2CppChar_ReadOnlyCollection_1_Il2CppChar0<T>(open: __il::Il2CppChar, expressions: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>, close: __il::Il2CppChar) = "VisitExpressions";
            inst fn VisitExpressions_Il2CppString1<T>(open: __il::Il2CppChar, expressions: __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<T>>, close: __il::Il2CppChar, seperator: __il::Gc<__il::Il2CppString>) = "VisitExpressions";
            virtual(10) fn VisitExtension(node: __il::Gc<crate::System::Linq::Expressions::Expression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(11) fn VisitGoto(node: __il::Gc<crate::System::Linq::Expressions::GotoExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(18) fn VisitIndex(node: __il::Gc<crate::System::Linq::Expressions::IndexExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(12) fn VisitInvocation(node: __il::Gc<crate::System::Linq::Expressions::InvocationExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(14) fn VisitLabel(node: __il::Gc<crate::System::Linq::Expressions::LabelExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(15) fn VisitLambda<T>(node: __il::Gc<crate::System::Linq::Expressions::Expression_1<T>>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(16) fn VisitLoop(node: __il::Gc<crate::System::Linq::Expressions::LoopExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(17) fn VisitMember(node: __il::Gc<crate::System::Linq::Expressions::MemberExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(19) fn VisitMethodCall(node: __il::Gc<crate::System::Linq::Expressions::MethodCallExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(20) fn VisitNewArray(node: __il::Gc<crate::System::Linq::Expressions::NewArrayExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(21) fn VisitParameter(node: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(23) fn VisitTry(node: __il::Gc<crate::System::Linq::Expressions::TryExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(24) fn VisitTypeBinary(node: __il::Gc<crate::System::Linq::Expressions::TypeBinaryExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            virtual(25) fn VisitUnary(node: __il::Gc<crate::System::Linq::Expressions::UnaryExpression>) -> __il::Gc<crate::System::Linq::Expressions::Expression>;
            inst fn _ctor() = ".ctor";
        }
    }
}
