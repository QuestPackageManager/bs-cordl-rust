use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+ProcessThreadTimes")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "ProcessThreadTimes", feature = "System+Diagnostics+ProcessThreadTimes")]
    class ProcessThreadTimes: __il::Il2CppObject {
        fields {
            pub create: i64,
            pub _cordl_exit: i64,
            pub kernel: i64,
            pub user: i64,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_TotalProcessorTime() -> crate::System::TimeSpan;
        }
    }
}
