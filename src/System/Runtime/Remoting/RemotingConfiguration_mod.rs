use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+RemotingConfiguration")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "RemotingConfiguration", feature = "System+Runtime+Remoting+RemotingConfiguration")]
    class RemotingConfiguration: __il::Il2CppObject {
        methods {
            static fn CustomErrorsEnabled(isLocalRequest: bool) -> bool;
            static fn IsActivationAllowed(svrType: __il::Gc<crate::System::Type>) -> bool;
            static fn IsRemotelyActivatedClientType(svrType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Remoting::ActivatedClientTypeEntry>;
            static fn IsWellKnownClientType(svrType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Runtime::Remoting::WellKnownClientTypeEntry>;
            static fn LoadDefaultDelayedChannels();
            static fn RegisterActivatedClientType(entry: __il::Gc<crate::System::Runtime::Remoting::ActivatedClientTypeEntry>);
            static fn RegisterActivatedServiceType(entry: __il::Gc<crate::System::Runtime::Remoting::ActivatedServiceTypeEntry>);
            static fn RegisterChannelTemplate(channel: __il::Gc<crate::System::Runtime::Remoting::ChannelData>);
            static fn RegisterChannels(channels: __il::Gc<crate::System::Collections::ArrayList>, onlyDelayed: bool);
            static fn RegisterClientProviderTemplate(prov: __il::Gc<crate::System::Runtime::Remoting::ProviderData>);
            static fn RegisterServerProviderTemplate(prov: __il::Gc<crate::System::Runtime::Remoting::ProviderData>);
            static fn RegisterTypes(types: __il::Gc<crate::System::Collections::ArrayList>);
            static fn RegisterWellKnownClientType(entry: __il::Gc<crate::System::Runtime::Remoting::WellKnownClientTypeEntry>);
            static fn RegisterWellKnownServiceType(entry: __il::Gc<crate::System::Runtime::Remoting::WellKnownServiceTypeEntry>);
            static fn SetCustomErrorsMode(mode: __il::Gc<__il::Il2CppString>);
            static fn get_ApplicationName() -> __il::Gc<__il::Il2CppString>;
            static fn get_ProcessId() -> __il::Gc<__il::Il2CppString>;
            static fn set_ApplicationName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
