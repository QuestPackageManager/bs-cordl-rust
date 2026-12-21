use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LightLambda")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LightLambda", feature = "System+Linq+Expressions+Interpreter+LightLambda")]
    class LightLambda: __il::Il2CppObject {
        fields {
            pub _closure: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>,
            pub _interpreter: __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>,
            pub _delegateCreator: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightDelegateCreator>,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LightLambda+DebugViewPrinter")]
            pub DebugViewPrinter = crate::System::Linq::Expressions::Interpreter::LightLambda_DebugViewPrinter;
        }
        methods {
            inst fn CreateCustomDelegate(delegateType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Delegate>;
            static fn GetRunDelegateCtor(delegateType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>, __il::Gc<crate::System::Delegate>>>;
            inst fn MakeDelegate(delegateType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Delegate>;
            inst fn MakeFrame() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>;
            static fn MakeRun0<TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun1<T0, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun10<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun11<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun12<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun13<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun14<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun15<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun2<T0, T1, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun3<T0, T1, T2, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun4<T0, T1, T2, T3, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun5<T0, T1, T2, T3, T4, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun6<T0, T1, T2, T3, T4, T5, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun7<T0, T1, T2, T3, T4, T5, T6, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun8<T0, T1, T2, T3, T4, T5, T6, T7, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRun9<T0, T1, T2, T3, T4, T5, T6, T7, T8, TRet>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunDelegateCtor(delegateType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Func_2<__il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>, __il::Gc<crate::System::Delegate>>>;
            static fn MakeRunVoid0(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid1<T0>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid10<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid11<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid12<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid13<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid14<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid15<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid2<T0, T1>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid3<T0, T1, T2>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid4<T0, T1, T2, T3>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid5<T0, T1, T2, T3, T4>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid6<T0, T1, T2, T3, T4, T5>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid7<T0, T1, T2, T3, T4, T5, T6>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid8<T0, T1, T2, T3, T4, T5, T6, T7>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            static fn MakeRunVoid9<T0, T1, T2, T3, T4, T5, T6, T7, T8>(lambda: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightLambda>) -> __il::Gc<crate::System::Delegate>;
            ctor fn New(delegateCreator: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightDelegateCreator>, closure: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>);
            inst fn Run(arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            inst fn Run0<TRet>() -> TRet;
            inst fn Run1<T0, TRet>(arg0: T0) -> TRet;
            inst fn Run10<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9) -> TRet;
            inst fn Run11<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9, arg10: T10) -> TRet;
            inst fn Run12<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9, arg10: T10, arg11: T11) -> TRet;
            inst fn Run13<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9, arg10: T10, arg11: T11, arg12: T12) -> TRet;
            inst fn Run14<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9, arg10: T10, arg11: T11, arg12: T12, arg13: T13) -> TRet;
            inst fn Run15<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9, arg10: T10, arg11: T11, arg12: T12, arg13: T13, arg14: T14) -> TRet;
            inst fn Run2<T0, T1, TRet>(arg0: T0, arg1: T1) -> TRet;
            inst fn Run3<T0, T1, T2, TRet>(arg0: T0, arg1: T1, arg2: T2) -> TRet;
            inst fn Run4<T0, T1, T2, T3, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3) -> TRet;
            inst fn Run5<T0, T1, T2, T3, T4, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4) -> TRet;
            inst fn Run6<T0, T1, T2, T3, T4, T5, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5) -> TRet;
            inst fn Run7<T0, T1, T2, T3, T4, T5, T6, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6) -> TRet;
            inst fn Run8<T0, T1, T2, T3, T4, T5, T6, T7, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7) -> TRet;
            inst fn Run9<T0, T1, T2, T3, T4, T5, T6, T7, T8, TRet>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8) -> TRet;
            inst fn RunVoid(arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            inst fn RunVoid0();
            inst fn RunVoid1<T0>(arg0: T0);
            inst fn RunVoid10<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9);
            inst fn RunVoid11<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9, arg10: T10);
            inst fn RunVoid12<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9, arg10: T10, arg11: T11);
            inst fn RunVoid13<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9, arg10: T10, arg11: T11, arg12: T12);
            inst fn RunVoid14<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9, arg10: T10, arg11: T11, arg12: T12, arg13: T13);
            inst fn RunVoid15<T0, T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8, arg9: T9, arg10: T10, arg11: T11, arg12: T12, arg13: T13, arg14: T14);
            inst fn RunVoid2<T0, T1>(arg0: T0, arg1: T1);
            inst fn RunVoid3<T0, T1, T2>(arg0: T0, arg1: T1, arg2: T2);
            inst fn RunVoid4<T0, T1, T2, T3>(arg0: T0, arg1: T1, arg2: T2, arg3: T3);
            inst fn RunVoid5<T0, T1, T2, T3, T4>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4);
            inst fn RunVoid6<T0, T1, T2, T3, T4, T5>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5);
            inst fn RunVoid7<T0, T1, T2, T3, T4, T5, T6>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6);
            inst fn RunVoid8<T0, T1, T2, T3, T4, T5, T6, T7>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7);
            inst fn RunVoid9<T0, T1, T2, T3, T4, T5, T6, T7, T8>(arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6, arg7: T7, arg8: T8);
            inst fn RunVoidRef2<T0, T1>(arg0: __il::ByRefMut<T0>, arg1: __il::ByRefMut<T1>);
            inst fn _ctor(delegateCreator: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightDelegateCreator>, closure: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::CompilerServices::IStrongBox>>>) = ".ctor";
            inst fn get_DebugView() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LightLambda+DebugViewPrinter")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LightLambda/DebugViewPrinter", feature = "System+Linq+Expressions+Interpreter+LightLambda+DebugViewPrinter")]
    class LightLambda_DebugViewPrinter: __il::Il2CppObject {
        fields {
            pub _interpreter: __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>,
            pub _tryStart: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub _handlerEnter: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<__il::Il2CppString>>>,
            pub _handlerExit: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>,
            pub _indent: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn AddHandlerExit(index: i32);
            inst fn AddTryStart(index: i32);
            inst fn Analyze();
            inst fn Dedent();
            inst fn EmitExits(sb: __il::Gc<crate::System::Text::StringBuilder>, index: i32);
            inst fn Indent();
            ctor fn New(interpreter: __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(interpreter: __il::Gc<crate::System::Linq::Expressions::Interpreter::Interpreter>) = ".ctor";
        }
    }
}
