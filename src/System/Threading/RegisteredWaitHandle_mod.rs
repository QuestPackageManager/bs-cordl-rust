use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+RegisteredWaitHandle")]
cordl_type! {
    #[il2cpp("System.Threading", "RegisteredWaitHandle", feature = "System+Threading+RegisteredWaitHandle")]
    class RegisteredWaitHandle: crate::System::MarshalByRefObject {
        fields {
            pub _waitObject: __il::Gc<crate::System::Threading::WaitHandle>,
            pub _callback: __il::Gc<crate::System::Threading::WaitOrTimerCallback>,
            pub _state: __il::Gc<__il::Il2CppObject>,
            pub _finalEvent: __il::Gc<crate::System::Threading::WaitHandle>,
            pub _cancelEvent: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub _timeout: crate::System::TimeSpan,
            pub _callsInProcess: i32,
            pub _executeOnlyOnce: bool,
            pub _unregistered: bool,
        }
        methods {
            inst fn DoCallBack(timedOut: __il::Gc<__il::Il2CppObject>);
            ctor fn New(waitObject: __il::Gc<crate::System::Threading::WaitHandle>, callback: __il::Gc<crate::System::Threading::WaitOrTimerCallback>, state: __il::Gc<__il::Il2CppObject>, timeout: crate::System::TimeSpan, executeOnlyOnce: bool);
            inst fn Unregister(waitObject: __il::Gc<crate::System::Threading::WaitHandle>) -> bool;
            inst fn Wait(state: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(waitObject: __il::Gc<crate::System::Threading::WaitHandle>, callback: __il::Gc<crate::System::Threading::WaitOrTimerCallback>, state: __il::Gc<__il::Il2CppObject>, timeout: crate::System::TimeSpan, executeOnlyOnce: bool) = ".ctor";
        }
    }
}
