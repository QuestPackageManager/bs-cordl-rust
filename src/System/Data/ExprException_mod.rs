use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+ExprException")]
cordl_type! {
    #[il2cpp("System.Data", "ExprException", feature = "System+Data+ExprException")]
    class ExprException: __il::Il2CppObject {
        methods {
            static fn AggregateArgument() -> __il::Gc<crate::System::Exception>;
            static fn AggregateUnbound(expr: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn AmbiguousBinop(op: i32, type1: __il::Gc<crate::System::Type>, type2: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            static fn ArgumentType(function: __il::Gc<__il::Il2CppString>, arg: i32, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            static fn ArgumentTypeInteger(function: __il::Gc<__il::Il2CppString>, arg: i32) -> __il::Gc<crate::System::Exception>;
            static fn BindFailure(relationName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::EvaluateException>;
            static fn ComputeNotAggregate(expr: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn DatatypeConvertion(type1: __il::Gc<crate::System::Type>, type2: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            static fn DatavalueConvertion(value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>, innerException: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception>;
            static fn EvalNoContext() -> __il::Gc<crate::System::Exception>;
            static fn ExpressionTooComplex() -> __il::Gc<crate::System::Exception>;
            static fn ExpressionUnbound(expr: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn FilterConvertion(expr: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn FunctionArgumentCount(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn FunctionArgumentOutOfRange(arg: __il::Gc<__il::Il2CppString>, func: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn InWithoutList() -> __il::Gc<crate::System::Exception>;
            static fn InWithoutParentheses() -> __il::Gc<crate::System::Exception>;
            static fn InvalidDate(date: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn InvalidHoursArgument() -> __il::Gc<crate::System::Exception>;
            static fn InvalidIsSyntax() -> __il::Gc<crate::System::Exception>;
            static fn InvalidMinutesArgument() -> __il::Gc<crate::System::Exception>;
            static fn InvalidName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn InvalidNameBracketing(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn InvalidPattern(pat: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn InvalidString(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn InvalidTimeZoneRange() -> __il::Gc<crate::System::Exception>;
            static fn InvalidType(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn InvokeArgument() -> __il::Gc<crate::System::Exception>;
            static fn LookupArgument() -> __il::Gc<crate::System::Exception>;
            static fn MismatchKindandTimeSpan() -> __il::Gc<crate::System::Exception>;
            static fn MissingOperand(before: __il::Gc<crate::System::Data::OperatorInfo>) -> __il::Gc<crate::System::Exception>;
            static fn MissingOperandBefore(op: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn MissingOperator(token: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn MissingRightParen() -> __il::Gc<crate::System::Exception>;
            static fn NYI(moreinfo: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn NonConstantArgument() -> __il::Gc<crate::System::Exception>;
            static fn Overflow(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            static fn SyntaxError() -> __il::Gc<crate::System::Exception>;
            static fn TooManyRightParentheses() -> __il::Gc<crate::System::Exception>;
            static fn TypeMismatch(expr: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn TypeMismatchInBinop(op: i32, type1: __il::Gc<crate::System::Type>, type2: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            static fn UnboundName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn UndefinedFunction(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn UnknownToken_Il2CppString_i32_0(token: __il::Gc<__il::Il2CppString>, position: i32) -> __il::Gc<crate::System::Exception> = "UnknownToken";
            static fn UnknownToken_Tokens_Tokens_i32_1(tokExpected: crate::System::Data::Tokens, tokCurr: crate::System::Data::Tokens, position: i32) -> __il::Gc<crate::System::Exception> = "UnknownToken";
            static fn UnresolvedRelation(name: __il::Gc<__il::Il2CppString>, expr: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Exception>;
            static fn UnsupportedDataType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Exception>;
            static fn UnsupportedOperator(op: i32) -> __il::Gc<crate::System::Exception>;
            static fn _Eval_Exception1(error: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Data::EvaluateException> = "_Eval";
            static fn _Eval_Il2CppString0(error: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::EvaluateException> = "_Eval";
            static fn _Expr(error: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::InvalidExpressionException>;
            static fn _Overflow(error: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::OverflowException>;
            static fn _Syntax(error: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Data::SyntaxErrorException>;
        }
    }
}
