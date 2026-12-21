use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+CallContext")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "CallContext", feature = "System+Runtime+Remoting+Messaging+CallContext")]
    class CallContext: __il::Il2CppObject {
        methods {
            static fn LogicalGetData(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            static fn LogicalSetData(name: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppObject>);
            ctor fn New();
            static fn SetCurrentCallContext(ctx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>) -> __il::Gc<__il::Il2CppObject>;
            static fn SetLogicalCallContext(callCtx: __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::LogicalCallContext>;
            inst fn _ctor() = ".ctor";
        }
    }
}
