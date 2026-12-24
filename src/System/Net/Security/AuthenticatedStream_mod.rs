use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Security+AuthenticatedStream")]
cordl_type! {
    #[il2cpp("System.Net.Security", "AuthenticatedStream", feature = "System+Net+Security+AuthenticatedStream")]
    class AuthenticatedStream: crate::System::IO::Stream, contract = AuthenticatedStream_Methods {
        fields {
            pub _InnerStream: __il::Gc<crate::System::IO::Stream>,
            pub _LeaveStreamOpen: bool,
        }
        methods {
            virtual(22) fn Dispose(disposing: bool);
            ctor fn New(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool);
            inst fn _ctor(innerStream: __il::Gc<crate::System::IO::Stream>, leaveInnerStreamOpen: bool) = ".ctor";
            inst fn get_InnerStream() -> __il::Gc<crate::System::IO::Stream>;
            abstract(42) fn get_IsAuthenticated() -> bool;
        }
    }
}
