use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+ApplicationOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "ApplicationOptions", feature = "Oculus+Platform+ApplicationOptions")]
    class ApplicationOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetDeeplinkMessage(value: __il::Gc<__il::Il2CppString>);
            inst fn SetDestinationApiName(value: __il::Gc<__il::Il2CppString>);
            inst fn SetLobbySessionId(value: __il::Gc<__il::Il2CppString>);
            inst fn SetMatchSessionId(value: __il::Gc<__il::Il2CppString>);
            inst fn SetRoomId(value: u64);
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::ApplicationOptions>) -> crate::System::IntPtr;
        }
    }
}
