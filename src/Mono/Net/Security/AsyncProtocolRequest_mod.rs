use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+Net+Security+AsyncProtocolRequest")]
cordl_type! {
    #[il2cpp("Mono.Net.Security", "AsyncProtocolRequest", feature = "Mono+Net+Security+AsyncProtocolRequest")]
    class AsyncProtocolRequest: __il::Il2CppObject, contract = AsyncProtocolRequest_Methods {
        fields {
            pub _Parent_k__BackingField: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>,
            pub _RunSynchronously_k__BackingField: bool,
            pub _UserResult_k__BackingField: i32,
            pub Started: i32,
            pub RequestedSize: i32,
            pub WriteRequested: i32,
            pub locker: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn InnerRead(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::Nullable_1<i32>>>;
            ctor fn New(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, sync: bool);
            inst fn ProcessOperation(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn RequestRead(_cordl_size: i32);
            inst fn RequestWrite();
            abstract(4) fn Run(status: crate::Mono::Net::Security::AsyncOperationStatus) -> crate::Mono::Net::Security::AsyncOperationStatus;
            inst fn StartOperation(cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::Mono::Net::Security::AsyncProtocolResult>>>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(parent: __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>, sync: bool) = ".ctor";
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Parent() -> __il::Gc<crate::Mono::Net::Security::MobileAuthenticatedStream>;
            inst fn get_RunSynchronously() -> bool;
            inst fn get_UserResult() -> i32;
            inst fn set_UserResult(value: i32);
        }
    }
}
