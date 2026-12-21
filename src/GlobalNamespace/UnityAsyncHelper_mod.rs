use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityAsyncHelper")]
cordl_type! {
    #[il2cpp("", "UnityAsyncHelper", feature = "UnityAsyncHelper")]
    class UnityAsyncHelper: __il::Il2CppObject {
        methods {
            static fn InvokeSafe_Func_1_0(asyncTask: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) = "InvokeSafe";
            static fn InvokeSafe_Func_2_A1<A>(asyncTask: __il::Gc<crate::System::Func_2<A, __il::Gc<crate::System::Threading::Tasks::Task>>>, firstParameter: A) = "InvokeSafe";
            static fn InvokeSafe_Func_3_A_B2<A, B>(asyncTask: __il::Gc<crate::System::Func_3<A, B, __il::Gc<crate::System::Threading::Tasks::Task>>>, firstParameter: A, secondParameter: B) = "InvokeSafe";
            static fn InvokeSafe_Func_4_A_B_C3<A, B, C>(asyncTask: __il::Gc<crate::System::Func_4<A, B, C, __il::Gc<crate::System::Threading::Tasks::Task>>>, firstParameter: A, secondParameter: B, thirdParameter: C) = "InvokeSafe";
            static fn InvokeSafe_Func_5_A_B_C_D4<A, B, C, D>(asyncTask: __il::Gc<crate::System::Func_5<A, B, C, D, __il::Gc<crate::System::Threading::Tasks::Task>>>, firstParameter: A, secondParameter: B, thirdParameter: C, fourthParameter: D) = "InvokeSafe";
            static fn WaitUntilAsync_ICoroutineStarter1(coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>, predicate: __il::Gc<crate::System::Func_1<bool>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WaitUntilAsync";
            static fn WaitUntilAsync_MonoBehaviour0(coroutineStarter: __il::Gc<crate::UnityEngine::MonoBehaviour>, predicate: __il::Gc<crate::System::Func_1<bool>>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WaitUntilAsync";
        }
    }
}
