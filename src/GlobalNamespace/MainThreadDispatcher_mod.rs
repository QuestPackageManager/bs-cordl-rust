use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainThreadDispatcher")]
cordl_type! {
    #[il2cpp("", "MainThreadDispatcher", feature = "MainThreadDispatcher")]
    class MainThreadDispatcher: __il::Il2CppObject {
        implements {
            crate::Zenject::ITickable,
        }
        fields {
            pub _dispatchQueue: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1<__il::Gc<crate::System::Action>>>,
        }
        methods {
            inst fn DispatchOnMainThread_Action0(action: __il::Gc<crate::System::Action>) = "DispatchOnMainThread";
            inst fn DispatchOnMainThread_Action_1_A1<A>(action: __il::Gc<crate::System::Action_1<A>>, firstParameter: A) = "DispatchOnMainThread";
            inst fn DispatchOnMainThread_Action_2_A_B2<A, B>(action: __il::Gc<crate::System::Action_2<A, B>>, firstParameter: A, secondParameter: B) = "DispatchOnMainThread";
            inst fn DispatchOnMainThread_Action_3_A_B_C3<A, B, C>(action: __il::Gc<crate::System::Action_3<A, B, C>>, firstParameter: A, secondParameter: B, thirdParameter: C) = "DispatchOnMainThread";
            inst fn DispatchOnMainThread_Action_4_A_B_C_D4<A, B, C, D>(action: __il::Gc<crate::System::Action_4<A, B, C, D>>, firstParameter: A, secondParameter: B, thirdParameter: C, fourthParameter: D) = "DispatchOnMainThread";
            ctor fn New();
            inst fn Tick();
            inst fn _ctor() = ".ctor";
        }
    }
}
