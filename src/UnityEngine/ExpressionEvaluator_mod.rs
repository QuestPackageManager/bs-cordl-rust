use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ExpressionEvaluator")]
cordl_type! {
    #[il2cpp("UnityEngine", "ExpressionEvaluator", feature = "UnityEngine+ExpressionEvaluator")]
    class ExpressionEvaluator: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+ExpressionEvaluator+Associativity")]
            pub Associativity = crate::UnityEngine::ExpressionEvaluator_Associativity;
            #[cfg(feature = "UnityEngine+ExpressionEvaluator+Expression")]
            pub Expression = crate::UnityEngine::ExpressionEvaluator_Expression;
            #[cfg(feature = "UnityEngine+ExpressionEvaluator+Op")]
            pub Op = crate::UnityEngine::ExpressionEvaluator_Op;
            #[cfg(feature = "UnityEngine+ExpressionEvaluator+Operator")]
            pub Operator = crate::UnityEngine::ExpressionEvaluator_Operator;
            #[cfg(feature = "UnityEngine+ExpressionEvaluator+PcgRandom")]
            pub PcgRandom = crate::UnityEngine::ExpressionEvaluator_PcgRandom;
        }
        methods {
            static fn Evaluate<T>(expression: __il::Gc<__il::Il2CppString>, value: __il::ByRefMut<T>, delayed: __il::ByRefMut<__il::Gc<crate::UnityEngine::ExpressionEvaluator_Expression>>) -> bool;
            static fn EvaluateDouble(tokens: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, value: __il::ByRefMut<f64>, index: i32, count: i32) -> bool;
            static fn EvaluateOp(values: __il::Gc<__il::Il2CppArray<f64>>, op: crate::UnityEngine::ExpressionEvaluator_Op, index: i32, count: i32) -> f64;
            static fn EvaluateTokens<T>(tokens: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, value: __il::ByRefMut<T>, index: i32, count: i32) -> bool;
            static fn ExpressionToTokens(expression: __il::Gc<__il::Il2CppString>, hasVariables: __il::ByRefMut<bool>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn FixUnaryOperators(tokens: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn InfixToRPN(tokens: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn IsCommand(token: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsDelayedFunction(token: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsOperator(token: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsVariable(token: __il::Gc<__il::Il2CppString>) -> bool;
            static fn NeedToPop(operatorStack: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<__il::Il2CppString>>>, newOperator: __il::Gc<crate::UnityEngine::ExpressionEvaluator_Operator>) -> bool;
            static fn PreFormatExpression(expression: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn TokenToOperator(token: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::ExpressionEvaluator_Operator>;
            static fn TryParse<T>(expression: __il::Gc<__il::Il2CppString>, result: __il::ByRefMut<T>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ExpressionEvaluator+Associativity")]
cordl_type! {
    #[il2cpp("UnityEngine", "ExpressionEvaluator/Associativity")]
    enum ExpressionEvaluator_Associativity: i32 {
        Left = 0i32,
        Right = 1i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ExpressionEvaluator+Expression")]
cordl_type! {
    #[il2cpp("UnityEngine", "ExpressionEvaluator/Expression", feature = "UnityEngine+ExpressionEvaluator+Expression")]
    class ExpressionEvaluator_Expression: __il::Il2CppObject {
        fields {
            pub rpnTokens: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub hasVariables: bool,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn Evaluate<T>(value: __il::ByRefMut<T>, index: i32, count: i32) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(expression: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(expression: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ExpressionEvaluator+Op")]
cordl_type! {
    #[il2cpp("UnityEngine", "ExpressionEvaluator/Op")]
    enum ExpressionEvaluator_Op: i32 {
        Add = 0i32,
        Sub = 1i32,
        Mul = 2i32,
        Div = 3i32,
        _cordl_Mod = 4i32 => "Mod",
        Neg = 5i32,
        Pow = 6i32,
        Sqrt = 7i32,
        Sin = 8i32,
        Cos = 9i32,
        Tan = 10i32,
        Floor = 11i32,
        Ceil = 12i32,
        Round = 13i32,
        Rand = 14i32,
        Linear = 15i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ExpressionEvaluator+Operator")]
cordl_type! {
    #[il2cpp("UnityEngine", "ExpressionEvaluator/Operator", feature = "UnityEngine+ExpressionEvaluator+Operator")]
    class ExpressionEvaluator_Operator: __il::Il2CppObject {
        fields {
            pub op: crate::UnityEngine::ExpressionEvaluator_Op,
            pub precedence: i32,
            pub associativity: crate::UnityEngine::ExpressionEvaluator_Associativity,
            pub inputs: i32,
        }
        methods {
            ctor fn New(op: crate::UnityEngine::ExpressionEvaluator_Op, precedence: i32, inputs: i32, associativity: crate::UnityEngine::ExpressionEvaluator_Associativity);
            inst fn _ctor(op: crate::UnityEngine::ExpressionEvaluator_Op, precedence: i32, inputs: i32, associativity: crate::UnityEngine::ExpressionEvaluator_Associativity) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ExpressionEvaluator+PcgRandom")]
cordl_type! {
    #[il2cpp("UnityEngine", "ExpressionEvaluator/PcgRandom", feature = "UnityEngine+ExpressionEvaluator+PcgRandom")]
    struct ExpressionEvaluator_PcgRandom {
        fields {
            pub increment: u64,
            pub state: u64,
        }
        methods {
            inst fn GetUInt() -> u32;
            static fn RotateRight(v: u32, rot: i32) -> u32;
            inst fn Step();
            static fn XshRr(s: u64) -> u32;
            inst fn _ctor(state: u64, sequence: u64) = ".ctor";
        }
    }
}
