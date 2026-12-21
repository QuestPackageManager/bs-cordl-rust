use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+GroupPresenceOptions")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "GroupPresenceOptions", feature = "Oculus+Platform+GroupPresenceOptions")]
    class GroupPresenceOptions: __il::Il2CppObject {
        fields {
            pub Handle: crate::System::IntPtr,
        }
        methods {
            virtual(1) fn Finalize();
            ctor fn New();
            inst fn SetDeeplinkMessageOverride(value: __il::Gc<__il::Il2CppString>);
            inst fn SetDestinationApiName(value: __il::Gc<__il::Il2CppString>);
            inst fn SetIsJoinable(value: bool);
            inst fn SetLobbySessionId(value: __il::Gc<__il::Il2CppString>);
            inst fn SetMatchSessionId(value: __il::Gc<__il::Il2CppString>);
            inst fn _ctor() = ".ctor";
            static fn op_Explicit(options: __il::Gc<crate::Oculus::Platform::GroupPresenceOptions>) -> crate::System::IntPtr;
        }
    }
}
