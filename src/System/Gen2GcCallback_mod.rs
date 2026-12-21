use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Gen2GcCallback")]
cordl_type! {
    #[il2cpp("System", "Gen2GcCallback", feature = "System+Gen2GcCallback")]
    class Gen2GcCallback: crate::System::Runtime::ConstrainedExecution::CriticalFinalizerObject {
        fields {
            pub _callback: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, bool>>,
            pub _weakTargetObj: crate::System::Runtime::InteropServices::GCHandle,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            static fn Register(callback: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, bool>>, targetObj: __il::Gc<__il::Il2CppObject>);
            inst fn Setup(callback: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, bool>>, targetObj: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
