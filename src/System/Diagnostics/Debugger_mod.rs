use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Debugger")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "Debugger", feature = "System+Diagnostics+Debugger")]
    class Debugger: __il::Il2CppObject {
        methods {
            static fn IsLogging() -> bool;
            static fn Log(level: i32, category: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>);
            static fn Log_icall(level: i32, category: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, message: __il::ByRefMut<__il::Gc<__il::Il2CppString>>);
            static fn NotifyOfCrossThreadDependency();
        }
    }
}
