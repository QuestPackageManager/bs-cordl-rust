use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+Stream")]
cordl_type! {
    #[il2cpp("System.IO", "Stream", feature = "System+IO+Stream")]
    class Stream: crate::System::MarshalByRefObject, contract = Stream_Methods {
        implements {
            crate::System::IAsyncDisposable,
            crate::System::IDisposable,
        }
        fields {
            pub _activeReadWriteTask: __il::Gc<crate::System::IO::Stream_ReadWriteTask>,
            pub _asyncActiveSemaphore: __il::Gc<crate::System::Threading::SemaphoreSlim>,
        }
        types {
            #[cfg(feature = "System+IO+Stream+NullStream")]
            pub NullStream = crate::System::IO::Stream_NullStream;
            #[cfg(feature = "System+IO+Stream+ReadWriteParameters")]
            pub ReadWriteParameters = crate::System::IO::Stream_ReadWriteParameters;
            #[cfg(feature = "System+IO+Stream+ReadWriteTask")]
            pub ReadWriteTask = crate::System::IO::Stream_ReadWriteTask;
            #[cfg(feature = "System+IO+Stream+SynchronousAsyncResult")]
            pub SynchronousAsyncResult = crate::System::IO::Stream_SynchronousAsyncResult;
            #[cfg(feature = "System+IO+Stream+__ReadAsync_g__FinishReadAsync_44_0_d")]
            pub __ReadAsync_g__FinishReadAsync_44_0_d = crate::System::IO::Stream___ReadAsync_g__FinishReadAsync_44_0_d;
        }
        methods {
            inst fn BeginEndReadAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>;
            inst fn BeginEndWriteAsync(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            virtual(25) fn BeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn BeginReadInternal(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>, serializeAsynchronously: bool, apm: bool) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(29) fn BeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn BeginWriteInternal(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>, serializeAsynchronously: bool, apm: bool) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn BlockingBeginRead(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            inst fn BlockingBeginWrite(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            static fn BlockingEndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            static fn BlockingEndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            virtual(21) fn Close();
            inst fn CopyToAsyncInternal(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn CopyToAsync_Stream0(destination: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::System::Threading::Tasks::Task> = "CopyToAsync";
            inst fn CopyToAsync_i32_1(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32) -> __il::Gc<crate::System::Threading::Tasks::Task> = "CopyToAsync";
            virtual(19) fn CopyToAsync_i32_CancellationToken2(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "CopyToAsync";
            inst fn CopyTo_Stream0(destination: __il::Gc<crate::System::IO::Stream>) = "CopyTo";
            virtual(20) fn CopyTo_i32_1(destination: __il::Gc<crate::System::IO::Stream>, bufferSize: i32) = "CopyTo";
            virtual(41) fn DisposeAsync() -> crate::System::Threading::Tasks::ValueTask;
            inst fn Dispose_0() = "Dispose";
            virtual(22) fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            virtual(26) fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(30) fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            inst fn EnsureAsyncActiveSemaphoreInitialized() -> __il::Gc<crate::System::Threading::SemaphoreSlim>;
            inst fn FinishTrackingAsyncOperation();
            inst fn FinishWriteAsync(writeTask: __il::Gc<crate::System::Threading::Tasks::Task>, localBuffer: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            abstract(23) fn Flush();
            inst fn FlushAsync_0() -> __il::Gc<crate::System::Threading::Tasks::Task> = "FlushAsync";
            virtual(24) fn FlushAsync_CancellationToken1(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "FlushAsync";
            inst fn GetCopyBufferSize() -> i32;
            inst fn HasOverriddenBeginEndRead() -> bool;
            inst fn HasOverriddenBeginEndWrite() -> bool;
            ctor fn New();
            inst fn ReadAsync_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>> = "ReadAsync";
            virtual(27) fn ReadAsync_Il2CppArray_i32_i32_CancellationToken1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<i32>> = "ReadAsync";
            virtual(28) fn ReadAsync_Memory_1_CancellationToken2(buffer: crate::System::Memory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask_1<i32> = "ReadAsync";
            virtual(37) fn ReadByte() -> i32;
            abstract(35) fn Read_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> i32 = "Read";
            virtual(36) fn Read_Span_1_1(buffer: crate::System::Span_1<u8>) -> i32 = "Read";
            inst fn RunReadWriteTask(readWriteTask: __il::Gc<crate::System::IO::Stream_ReadWriteTask>);
            inst fn RunReadWriteTaskWhenReady(asyncWaiter: __il::Gc<crate::System::Threading::Tasks::Task>, readWriteTask: __il::Gc<crate::System::IO::Stream_ReadWriteTask>);
            abstract(33) fn Seek(offset: i64, origin: crate::System::IO::SeekOrigin) -> i64;
            abstract(34) fn SetLength(value: i64);
            inst fn WriteAsync_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(31) fn WriteAsync_Il2CppArray_i32_i32_CancellationToken1(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "WriteAsync";
            virtual(32) fn WriteAsync_ReadOnlyMemory_1_CancellationToken2(buffer: crate::System::ReadOnlyMemory_1<u8>, cancellationToken: crate::System::Threading::CancellationToken) -> crate::System::Threading::Tasks::ValueTask = "WriteAsync";
            virtual(40) fn WriteByte(value: u8);
            abstract(38) fn Write_Il2CppArray_i32_i32_0(buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32) = "Write";
            virtual(39) fn Write_ReadOnlySpan_1_1(buffer: crate::System::ReadOnlySpan_1<u8>) = "Write";
            static fn _ReadAsync_g__FinishReadAsync_44_0(readTask: __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>, localBuffer: __il::Gc<__il::Il2CppArray<u8>>, localDestination: crate::System::Memory_1<u8>) -> crate::System::Threading::Tasks::ValueTask_1<i32> = "<ReadAsync>g__FinishReadAsync|44_0";
            inst fn _ctor() = ".ctor";
            abstract(8) fn get_CanRead() -> bool;
            abstract(9) fn get_CanSeek() -> bool;
            virtual(10) fn get_CanTimeout() -> bool;
            abstract(11) fn get_CanWrite() -> bool;
            abstract(12) fn get_Length() -> i64;
            abstract(13) fn get_Position() -> i64;
            virtual(15) fn get_ReadTimeout() -> i32;
            virtual(17) fn get_WriteTimeout() -> i32;
            abstract(14) fn set_Position(value: i64);
            virtual(16) fn set_ReadTimeout(value: i32);
            virtual(18) fn set_WriteTimeout(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+Stream+ReadWriteParameters")]
cordl_type! {
    #[il2cpp("System.IO", "Stream/ReadWriteParameters", feature = "System+IO+Stream+ReadWriteParameters")]
    struct Stream_ReadWriteParameters {
        fields {
            pub Buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub Offset: i32,
            pub Count: i32,
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+Stream+ReadWriteTask")]
cordl_type! {
    #[il2cpp("System.IO", "Stream/ReadWriteTask", feature = "System+IO+Stream+ReadWriteTask")]
    class Stream_ReadWriteTask: crate::System::Threading::Tasks::Task_1<i32>, fields_at = 0x54 {
        implements {
            crate::System::Threading::Tasks::ITaskCompletionAction,
        }
        fields {
            pub _isRead: bool,
            pub _apm: bool,
            pub _stream: __il::Gc<crate::System::IO::Stream>,
            pub _buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub _offset: i32,
            pub _count: i32,
            pub _callback: __il::Gc<crate::System::AsyncCallback>,
            pub _context: __il::Gc<crate::System::Threading::ExecutionContext>,
        }
        methods {
            inst fn ClearBeginState();
            static fn InvokeAsyncCallback(completedTask: __il::Gc<__il::Il2CppObject>);
            ctor fn New(isRead: bool, apm: bool, function: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, i32>>, state: __il::Gc<__il::Il2CppObject>, stream: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>);
            inst fn System_Threading_Tasks_ITaskCompletionAction_Invoke(completingTask: __il::Gc<crate::System::Threading::Tasks::Task>) = "System.Threading.Tasks.ITaskCompletionAction.Invoke";
            inst fn System_Threading_Tasks_ITaskCompletionAction_get_InvokeMayRunArbitraryCode() -> bool = "System.Threading.Tasks.ITaskCompletionAction.get_InvokeMayRunArbitraryCode";
            inst fn _ctor(isRead: bool, apm: bool, function: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, i32>>, state: __il::Gc<__il::Il2CppObject>, stream: __il::Gc<crate::System::IO::Stream>, buffer: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, count: i32, callback: __il::Gc<crate::System::AsyncCallback>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+Stream+SynchronousAsyncResult")]
cordl_type! {
    #[il2cpp("System.IO", "Stream/SynchronousAsyncResult", feature = "System+IO+Stream+SynchronousAsyncResult")]
    class Stream_SynchronousAsyncResult: __il::Il2CppObject {
        implements {
            crate::System::IAsyncResult,
        }
        fields {
            pub _stateObject: __il::Gc<__il::Il2CppObject>,
            pub _isWrite: bool,
            pub _waitHandle: __il::Gc<crate::System::Threading::ManualResetEvent>,
            pub _exceptionInfo: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>,
            pub _endXxxCalled: bool,
            pub _bytesRead: i32,
        }
        methods {
            static fn EndRead(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> i32;
            static fn EndWrite(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            ctor fn New_Exception_Il2CppObject__cordl_bool2(ex: __il::Gc<crate::System::Exception>, asyncStateObject: __il::Gc<__il::Il2CppObject>, isWrite: bool);
            ctor fn New_Il2CppObject1(asyncStateObject: __il::Gc<__il::Il2CppObject>);
            ctor fn New_i32_Il2CppObject0(bytesRead: i32, asyncStateObject: __il::Gc<__il::Il2CppObject>);
            inst fn ThrowIfError();
            inst fn _ctor_Exception_Il2CppObject__cordl_bool2(ex: __il::Gc<crate::System::Exception>, asyncStateObject: __il::Gc<__il::Il2CppObject>, isWrite: bool) = ".ctor";
            inst fn _ctor_Il2CppObject1(asyncStateObject: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_i32_Il2CppObject0(bytesRead: i32, asyncStateObject: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_AsyncState() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_AsyncWaitHandle() -> __il::Gc<crate::System::Threading::WaitHandle>;
            inst fn get_CompletedSynchronously() -> bool;
            inst fn get_IsCompleted() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+IO+Stream+__ReadAsync_g__FinishReadAsync_44_0_d")]
cordl_type! {
    #[il2cpp("System.IO", "Stream/<<ReadAsync>g__FinishReadAsync|44_0>d", feature = "System+IO+Stream+__ReadAsync_g__FinishReadAsync_44_0_d")]
    struct Stream___ReadAsync_g__FinishReadAsync_44_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncValueTaskMethodBuilder_1<i32>,
            pub readTask: __il::Gc<crate::System::Threading::Tasks::Task_1<i32>>,
            pub localBuffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub localDestination: crate::System::Memory_1<u8>,
            pub __u__1: crate::System::Runtime::CompilerServices::ConfiguredTaskAwaitable_1_ConfiguredTaskAwaiter<i32>,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
