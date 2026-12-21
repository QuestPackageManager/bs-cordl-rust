use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+CommandStream")]
cordl_type! {
    #[il2cpp("System.Net", "CommandStream", feature = "System+Net+CommandStream")]
    class CommandStream: crate::System::Net::NetworkStreamWrapper {
        fields {
            pub _recoverableFailure: bool,
            pub _request: __il::Gc<crate::System::Net::WebRequest>,
            pub _isAsync: bool,
            pub _aborted: bool,
            pub _commands: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::CommandStream_PipelineEntry>>>,
            pub _index: i32,
            pub _doRead: bool,
            pub _doSend: bool,
            pub _currentResponseDescription: __il::Gc<crate::System::Net::ResponseDescription>,
            pub _abortReason: __il::Gc<__il::Il2CppString>,
            pub _buffer: __il::Gc<__il::Il2CppString>,
            pub _encoding: __il::Gc<crate::System::Text::Encoding>,
            pub _decoder: __il::Gc<crate::System::Text::Decoder>,
        }
        types {
            #[cfg(feature = "System+Net+CommandStream+PipelineEntry")]
            pub PipelineEntry = crate::System::Net::CommandStream_PipelineEntry;
            #[cfg(feature = "System+Net+CommandStream+PipelineEntryFlags")]
            pub PipelineEntryFlags = crate::System::Net::CommandStream_PipelineEntryFlags;
            #[cfg(feature = "System+Net+CommandStream+PipelineInstruction")]
            pub PipelineInstruction = crate::System::Net::CommandStream_PipelineInstruction;
        }
        methods {
            virtual(42) fn Abort(e: __il::Gc<crate::System::Exception>);
            virtual(44) fn BuildCommandsList(request: __il::Gc<crate::System::Net::WebRequest>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::CommandStream_PipelineEntry>>>;
            inst fn CheckContinuePipeline();
            virtual(46) fn CheckValid(response: __il::Gc<crate::System::Net::ResponseDescription>, validThrough: __il::ByRefMut<i32>, completeLength: __il::ByRefMut<i32>) -> bool;
            virtual(43) fn ClearState();
            inst fn ContinueCommandPipeline() -> __il::Gc<crate::System::IO::Stream>;
            virtual(22) fn Dispose(disposing: bool);
            inst fn GenerateException_FtpStatusCode_Il2CppString1(code: crate::System::Net::FtpStatusCode, statusDescription: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception> = "GenerateException";
            inst fn GenerateException_Il2CppString_WebExceptionStatus0(message: __il::Gc<__il::Il2CppString>, status: crate::System::Net::WebExceptionStatus, innerException: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Exception> = "GenerateException";
            inst fn InitCommandPipeline(request: __il::Gc<crate::System::Net::WebRequest>, commands: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::CommandStream_PipelineEntry>>>, isAsync: bool);
            inst fn InvokeRequestCallback(obj: __il::Gc<__il::Il2CppObject>);
            inst fn MarkAsRecoverableFailure();
            ctor fn New(client: __il::Gc<crate::System::Net::Sockets::TcpClient>);
            virtual(45) fn PipelineCallback(entry: __il::Gc<crate::System::Net::CommandStream_PipelineEntry>, response: __il::Gc<crate::System::Net::ResponseDescription>, timeout: bool, stream: __il::ByRefMut<__il::Gc<crate::System::IO::Stream>>) -> crate::System::Net::CommandStream_PipelineInstruction;
            inst fn PostReadCommandProcessing(stream: __il::ByRefMut<__il::Gc<crate::System::IO::Stream>>) -> bool;
            inst fn PostSendCommandProcessing(stream: __il::ByRefMut<__il::Gc<crate::System::IO::Stream>>) -> bool;
            static fn ReadCallback(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            inst fn ReceiveCommandResponse() -> __il::Gc<crate::System::Net::ResponseDescription>;
            inst fn ReceiveCommandResponseCallback(state: __il::Gc<crate::System::Net::ReceiveState>, bytesRead: i32);
            inst fn SubmitRequest(request: __il::Gc<crate::System::Net::WebRequest>, isAsync: bool, readInitalResponseOnConnect: bool) -> __il::Gc<crate::System::IO::Stream>;
            static fn WriteCallback(asyncResult: __il::Gc<crate::System::IAsyncResult>);
            inst fn _ctor(client: __il::Gc<crate::System::Net::Sockets::TcpClient>) = ".ctor";
            inst fn get_Encoding() -> __il::Gc<crate::System::Text::Encoding>;
            inst fn get_RecoverableFailure() -> bool;
            inst fn set_Encoding(value: __il::Gc<crate::System::Text::Encoding>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+CommandStream+PipelineEntry")]
cordl_type! {
    #[il2cpp("System.Net", "CommandStream/PipelineEntry", feature = "System+Net+CommandStream+PipelineEntry")]
    class CommandStream_PipelineEntry: __il::Il2CppObject {
        fields {
            pub Command: __il::Gc<__il::Il2CppString>,
            pub Flags: crate::System::Net::CommandStream_PipelineEntryFlags,
        }
        methods {
            inst fn HasFlag(flags: crate::System::Net::CommandStream_PipelineEntryFlags) -> bool;
            ctor fn New_CommandStream_PipelineEntryFlags1(command: __il::Gc<__il::Il2CppString>, flags: crate::System::Net::CommandStream_PipelineEntryFlags);
            ctor fn New_Il2CppString0(command: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_CommandStream_PipelineEntryFlags1(command: __il::Gc<__il::Il2CppString>, flags: crate::System::Net::CommandStream_PipelineEntryFlags) = ".ctor";
            inst fn _ctor_Il2CppString0(command: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+CommandStream+PipelineEntryFlags")]
cordl_type! {
    #[il2cpp("System.Net", "CommandStream/PipelineEntryFlags")]
    enum CommandStream_PipelineEntryFlags: i32 {
        CreateDataConnection = 4i32,
        DontLogParameter = 8i32,
        GiveDataStream = 2i32,
        UserCommand = 1i32,
    }
}
#[cfg(feature = "cordl_class_System+Net+CommandStream+PipelineInstruction")]
cordl_type! {
    #[il2cpp("System.Net", "CommandStream/PipelineInstruction")]
    enum CommandStream_PipelineInstruction: i32 {
        Abort = 0i32,
        Advance = 1i32,
        GiveStream = 4i32,
        Pause = 2i32,
        Reread = 3i32,
    }
}
