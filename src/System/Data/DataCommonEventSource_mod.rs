use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataCommonEventSource")]
cordl_type! {
    #[il2cpp("System.Data", "DataCommonEventSource", feature = "System+Data+DataCommonEventSource")]
    class DataCommonEventSource: crate::System::Diagnostics::Tracing::EventSource {
        methods {
            inst fn EnterScope_Il2CppString0(message: __il::Gc<__il::Il2CppString>) -> i64 = "EnterScope";
            inst fn EnterScope_T1_1<T1>(format: __il::Gc<__il::Il2CppString>, arg1: T1) -> i64 = "EnterScope";
            inst fn EnterScope_T1_T2_2<T1, T2>(format: __il::Gc<__il::Il2CppString>, arg1: T1, arg2: T2) -> i64 = "EnterScope";
            inst fn EnterScope_T1_T2_T3_3<T1, T2, T3>(format: __il::Gc<__il::Il2CppString>, arg1: T1, arg2: T2, arg3: T3) -> i64 = "EnterScope";
            inst fn EnterScope_T1_T2_T3_T4_4<T1, T2, T3, T4>(format: __il::Gc<__il::Il2CppString>, arg1: T1, arg2: T2, arg3: T3, arg4: T4) -> i64 = "EnterScope";
            inst fn ExitScope(scopeId: i64);
            ctor fn New();
            inst fn Trace_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "Trace";
            inst fn Trace_T0_1<T0>(format: __il::Gc<__il::Il2CppString>, arg0: T0) = "Trace";
            inst fn Trace_T0_T1_2<T0, T1>(format: __il::Gc<__il::Il2CppString>, arg0: T0, arg1: T1) = "Trace";
            inst fn Trace_T0_T1_T2_3<T0, T1, T2>(format: __il::Gc<__il::Il2CppString>, arg0: T0, arg1: T1, arg2: T2) = "Trace";
            inst fn Trace_T0_T1_T2_T3_4<T0, T1, T2, T3>(format: __il::Gc<__il::Il2CppString>, arg0: T0, arg1: T1, arg2: T2, arg3: T3) = "Trace";
            inst fn Trace_T0_T1_T2_T3_T4_5<T0, T1, T2, T3, T4>(format: __il::Gc<__il::Il2CppString>, arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4) = "Trace";
            inst fn Trace_T0_T1_T2_T3_T4_T5_T6_6<T0, T1, T2, T3, T4, T5, T6>(format: __il::Gc<__il::Il2CppString>, arg0: T0, arg1: T1, arg2: T2, arg3: T3, arg4: T4, arg5: T5, arg6: T6) = "Trace";
            inst fn _ctor() = ".ctor";
        }
    }
}
