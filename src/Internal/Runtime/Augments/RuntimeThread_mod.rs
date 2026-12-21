use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Internal+Runtime+Augments+RuntimeThread")]
cordl_type! {
    #[il2cpp("Internal.Runtime.Augments", "RuntimeThread", feature = "Internal+Runtime+Augments+RuntimeThread")]
    class RuntimeThread: __il::Il2CppObject {
        fields {
            pub thread: __il::Gc<crate::System::Threading::Thread>,
        }
        methods {
            static fn Create(start: __il::Gc<crate::System::Threading::ParameterizedThreadStart>, maxStackSize: i32) -> __il::Gc<crate::Internal::Runtime::Augments::RuntimeThread>;
            static fn GetCurrentProcessorId() -> i32;
            ctor fn New(t: __il::Gc<crate::System::Threading::Thread>);
            static fn Sleep(millisecondsTimeout: i32);
            static fn SpinWait(iterations: i32) -> bool;
            inst fn Start(state: __il::Gc<__il::Il2CppObject>);
            static fn Yield() -> bool;
            inst fn _ctor(t: __il::Gc<crate::System::Threading::Thread>) = ".ctor";
            inst fn set_IsBackground(value: bool);
        }
    }
}
