use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+WebOperation")]
cordl_type! {
    #[il2cpp("System.Net", "WebOperation", feature = "System+Net+WebOperation")]
    class WebOperation: __il::Il2CppObject {
        fields {
            pub _Request_k__BackingField: __il::Gc<crate::System::Net::HttpWebRequest>,
            pub _Connection_k__BackingField: __il::Gc<crate::System::Net::WebConnection>,
            pub _ServicePoint_k__BackingField: __il::Gc<crate::System::Net::ServicePoint>,
            pub _WriteBuffer_k__BackingField: __il::Gc<crate::System::Net::BufferOffsetSize>,
            pub _IsNtlmChallenge_k__BackingField: bool,
            pub cts: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub requestTask: __il::Gc<crate::System::Net::WebCompletionSource_1<__il::Gc<crate::System::Net::WebRequestStream>>>,
            pub requestWrittenTask: __il::Gc<crate::System::Net::WebCompletionSource_1<__il::Gc<crate::System::Net::WebRequestStream>>>,
            pub responseTask: __il::Gc<crate::System::Net::WebCompletionSource_1<__il::Gc<crate::System::Net::WebResponseStream>>>,
            pub finishedTask: __il::Gc<crate::System::Net::WebCompletionSource_1<crate::System::ValueTuple_2<bool, __il::Gc<crate::System::Net::WebOperation>>>>,
            pub writeStream: __il::Gc<crate::System::Net::WebRequestStream>,
            pub responseStream: __il::Gc<crate::System::Net::WebResponseStream>,
            pub disposedInfo: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>,
            pub closedInfo: __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>,
            pub priorityRequest: __il::Gc<crate::System::Net::WebOperation>,
            pub requestSent: i32,
            pub finished: i32,
        }
        methods {
            inst fn Abort();
            inst fn CheckDisposed(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>;
            inst fn CheckThrowDisposed(throwIt: bool, field: __il::ByRefMut<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>) -> __il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>;
            inst fn Close();
            inst fn CompleteRequestWritten(stream: __il::Gc<crate::System::Net::WebRequestStream>, error: __il::Gc<crate::System::Exception>);
            inst fn Finish(ok: bool, error: __il::Gc<crate::System::Exception>);
            inst fn GetRequestStream() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::IO::Stream>>>;
            inst fn GetRequestStreamInternal() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::WebRequestStream>>>;
            inst fn GetResponseStream() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Net::WebResponseStream>>>;
            ctor fn New(request: __il::Gc<crate::System::Net::HttpWebRequest>, writeBuffer: __il::Gc<crate::System::Net::BufferOffsetSize>, isNtlmChallenge: bool, cancellationToken: crate::System::Threading::CancellationToken);
            inst fn RegisterRequest(servicePoint: __il::Gc<crate::System::Net::ServicePoint>, connection: __il::Gc<crate::System::Net::WebConnection>);
            inst fn Run();
            inst fn SetCanceled();
            inst fn SetDisposed(field: __il::ByRefMut<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>>) -> crate::System::ValueTuple_2<__il::Gc<crate::System::Runtime::ExceptionServices::ExceptionDispatchInfo>, bool>;
            inst fn SetError(error: __il::Gc<crate::System::Exception>);
            inst fn SetPriorityRequest(operation: __il::Gc<crate::System::Net::WebOperation>);
            inst fn ThrowIfClosedOrDisposed_0() = "ThrowIfClosedOrDisposed";
            inst fn ThrowIfClosedOrDisposed_CancellationToken1(cancellationToken: crate::System::Threading::CancellationToken) = "ThrowIfClosedOrDisposed";
            inst fn ThrowIfDisposed_0() = "ThrowIfDisposed";
            inst fn ThrowIfDisposed_CancellationToken1(cancellationToken: crate::System::Threading::CancellationToken) = "ThrowIfDisposed";
            inst fn _RegisterRequest_b__48_0() = "<RegisterRequest>b__48_0";
            inst fn _ctor(request: __il::Gc<crate::System::Net::HttpWebRequest>, writeBuffer: __il::Gc<crate::System::Net::BufferOffsetSize>, isNtlmChallenge: bool, cancellationToken: crate::System::Threading::CancellationToken) = ".ctor";
            inst fn get_Aborted() -> bool;
            inst fn get_Closed() -> bool;
            inst fn get_Connection() -> __il::Gc<crate::System::Net::WebConnection>;
            inst fn get_Finished() -> __il::Gc<crate::System::Net::WebCompletionSource_1<crate::System::ValueTuple_2<bool, __il::Gc<crate::System::Net::WebOperation>>>>;
            inst fn get_IsNtlmChallenge() -> bool;
            inst fn get_Request() -> __il::Gc<crate::System::Net::HttpWebRequest>;
            inst fn get_ServicePoint() -> __il::Gc<crate::System::Net::ServicePoint>;
            inst fn get_WriteBuffer() -> __il::Gc<crate::System::Net::BufferOffsetSize>;
            inst fn get_WriteStream() -> __il::Gc<crate::System::Net::WebRequestStream>;
            inst fn set_Connection(value: __il::Gc<crate::System::Net::WebConnection>);
            inst fn set_ServicePoint(value: __il::Gc<crate::System::Net::ServicePoint>);
        }
    }
}
