use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HealthCheckService")]
cordl_type! {
    #[il2cpp("", "HealthCheckService", feature = "HealthCheckService")]
    class HealthCheckService: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IHealthCheckService,
            crate::GlobalNamespace::IPollable,
            crate::System::IDisposable,
        }
        fields {
            pub _port: i32,
            pub _runThread: __il::Gc<crate::System::Threading::Thread>,
            pub _disposed: bool,
            pub _manualResetEvent: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub _listener: __il::Gc<crate::System::Net::HttpListener>,
        }
        consts {
            kTimeoutLengthMs: i32 = 1000i32;
        }
        methods {
            inst fn Dispose();
            ctor fn New(port: i32);
            inst fn PollUpdate();
            inst fn Run();
            inst fn _ctor(port: i32) = ".ctor";
        }
    }
}
