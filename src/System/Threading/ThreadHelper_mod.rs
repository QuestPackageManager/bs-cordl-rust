use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+ThreadHelper")]
cordl_type! {
    #[il2cpp("System.Threading", "ThreadHelper", feature = "System+Threading+ThreadHelper")]
    class ThreadHelper: __il::Il2CppObject {
        fields {
            pub _start: __il::Gc<crate::System::Delegate>,
            pub _startArg: __il::Gc<__il::Il2CppObject>,
            pub _executionContext: __il::Gc<crate::System::Threading::ExecutionContext>,
        }
        methods {
            ctor fn New(start: __il::Gc<crate::System::Delegate>);
            inst fn SetExecutionContextHelper(ec: __il::Gc<crate::System::Threading::ExecutionContext>);
            inst fn ThreadStart_1() = "ThreadStart";
            static fn ThreadStart_Context(state: __il::Gc<__il::Il2CppObject>);
            inst fn ThreadStart_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) = "ThreadStart";
            inst fn _ctor(start: __il::Gc<crate::System::Delegate>) = ".ctor";
        }
    }
}
