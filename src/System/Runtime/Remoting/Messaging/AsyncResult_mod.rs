use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Messaging+AsyncResult")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Messaging", "AsyncResult", feature = "System+Runtime+Remoting+Messaging+AsyncResult")]
    class AsyncResult: __il::Il2CppObject {
        implements {
            crate::System::IAsyncResult,
            crate::System::Runtime::Remoting::Messaging::IMessageSink,
            crate::System::Threading::IThreadPoolWorkItem,
        }
        fields {
            pub async_state: __il::Gc<__il::Il2CppObject>,
            pub handle: __il::Gc<crate::System::Threading::WaitHandle>,
            pub async_delegate: __il::Gc<__il::Il2CppObject>,
            pub data: crate::System::IntPtr,
            pub object_data: __il::Gc<__il::Il2CppObject>,
            pub sync_completed: bool,
            pub completed: bool,
            pub endinvoke_called: bool,
            pub async_callback: __il::Gc<__il::Il2CppObject>,
            pub current: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub original: __il::Gc<crate::System::Threading::ExecutionContext>,
            pub add_time: i64,
            pub call_message: __il::Gc<crate::System::Runtime::Remoting::Messaging::MonoMethodMessage>,
            pub message_ctrl: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>,
            pub reply_message: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>,
            pub orig_cb: __il::Gc<crate::System::Threading::WaitCallback>,
        }
        methods {
            virtual(18) fn AsyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            inst fn EndInvoke() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            virtual(19) fn GetReplyMessage() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn Invoke() -> __il::Gc<__il::Il2CppObject>;
            ctor fn New();
            inst fn SetCompletedSynchronously(completed: bool);
            virtual(20) fn SetMessageCtrl(mc: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>);
            virtual(21) fn SyncProcessMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn System_Threading_IThreadPoolWorkItem_ExecuteWorkItem() = "System.Threading.IThreadPoolWorkItem.ExecuteWorkItem";
            inst fn System_Threading_IThreadPoolWorkItem_MarkAborted(tae: __il::Gc<crate::System::Threading::ThreadAbortException>) = "System.Threading.IThreadPoolWorkItem.MarkAborted";
            inst fn _ctor() = ".ctor";
            virtual(16) fn get_AsyncDelegate() -> __il::Gc<__il::Il2CppObject>;
            virtual(12) fn get_AsyncState() -> __il::Gc<__il::Il2CppObject>;
            virtual(13) fn get_AsyncWaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle>;
            inst fn get_CallMessage() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::MonoMethodMessage>;
            virtual(14) fn get_CompletedSynchronously() -> bool;
            inst fn get_EndInvokeCalled() -> bool;
            virtual(15) fn get_IsCompleted() -> bool;
            inst fn get_NextSink() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
            inst fn set_CallMessage(value: __il::Gc<crate::System::Runtime::Remoting::Messaging::MonoMethodMessage>);
            inst fn set_EndInvokeCalled(value: bool);
        }
    }
}
