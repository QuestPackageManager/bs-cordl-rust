use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Stopwatch")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "Stopwatch", feature = "System+Diagnostics+Stopwatch")]
    class Stopwatch: __il::Il2CppObject {
        fields {
            pub elapsed: i64,
            pub started: i64,
            pub is_running: bool,
        }
        methods {
            static fn GetTimestamp() -> i64;
            ctor fn New();
            inst fn Reset();
            inst fn Restart();
            inst fn Start();
            static fn StartNew() -> __il::Gc<crate::System::Diagnostics::Stopwatch>;
            inst fn Stop();
            inst fn _ctor() = ".ctor";
            inst fn get_Elapsed() -> crate::System::TimeSpan;
            inst fn get_ElapsedMilliseconds() -> i64;
            inst fn get_ElapsedTicks() -> i64;
            inst fn get_IsRunning() -> bool;
        }
    }
}
