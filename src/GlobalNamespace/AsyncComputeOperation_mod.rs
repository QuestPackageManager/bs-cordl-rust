use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AsyncComputeOperation")]
cordl_type! {
    #[il2cpp("", "AsyncComputeOperation", feature = "AsyncComputeOperation")]
    class AsyncComputeOperation: __il::Il2CppObject, contract = AsyncComputeOperation_Methods {
        fields {
            pub _timeoutMs: i32,
            pub _stopwatch: __il::Gc<crate::System::Diagnostics::Stopwatch>,
        }
        methods {
            abstract(4) fn Execute(disposed: bool);
            ctor fn New(timeoutMs: i32);
            inst fn _ctor(timeoutMs: i32) = ".ctor";
            inst fn get_elapsedTime() -> f64;
            inst fn get_hasTimedOut() -> bool;
        }
    }
}
