use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Http+PlatformHelper")]
cordl_type! {
    #[il2cpp("System.Net.Http", "PlatformHelper", feature = "System+Net+Http+PlatformHelper")]
    class PlatformHelper: __il::Il2CppObject {
        methods {
            static fn CreateStreamContent(stream: __il::Gc<crate::System::IO::Stream>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Net::Http::StreamContent>;
            static fn GetSingleHeaderString(name: __il::Gc<__il::Il2CppString>, values: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<__il::Il2CppString>;
            static fn IsContentHeader(name: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
