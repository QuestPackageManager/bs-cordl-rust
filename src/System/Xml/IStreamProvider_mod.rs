use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+IStreamProvider")]
cordl_type! {
    #[il2cpp("System.Xml", "IStreamProvider", feature = "System+Xml+IStreamProvider")]
    interface IStreamProvider, contract = IStreamProvider_Methods {
        methods {
            virtual(0) fn GetStream() -> __il::Gc<crate::System::IO::Stream>;
            virtual(1) fn ReleaseStream(stream: __il::Gc<crate::System::IO::Stream>);
        }
    }
}
