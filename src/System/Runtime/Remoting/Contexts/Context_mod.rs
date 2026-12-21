use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+Context")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "Context", feature = "System+Runtime+Remoting+Contexts+Context")]
    class Context: __il::Il2CppObject {
        fields {
            pub domain_id: i32,
            pub context_id: i32,
            pub static_data: crate::System::UIntPtr,
            pub data: crate::System::UIntPtr,
            pub server_context_sink_chain: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
            pub client_context_sink_chain: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>,
            pub context_properties: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Remoting::Contexts::IContextProperty>>>,
            pub _localDataStore: __il::Gc<crate::System::LocalDataStoreHolder>,
            pub context_dynamic_properties: __il::Gc<crate::System::Runtime::Remoting::Contexts::DynamicPropertyCollection>,
            pub callback_object: __il::Gc<crate::System::Runtime::Remoting::Contexts::ContextCallbackObject>,
        }
        methods {
            static fn AllocateDataSlot() -> __il::Gc<crate::System::LocalDataStoreSlot>;
            static fn AllocateNamedDataSlot(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::LocalDataStoreSlot>;
            inst fn CreateEnvoySink(serverObject: __il::Gc<crate::System::MarshalByRefObject>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
            static fn CreateNewContext(msg: __il::Gc<crate::System::Runtime::Remoting::Activation::IConstructionCallMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>;
            inst fn CreateServerObjectSinkChain(obj: __il::Gc<crate::System::MarshalByRefObject>, forceInternalExecute: bool) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
            inst fn DoCallBack(deleg: __il::Gc<crate::System::Runtime::Remoting::Contexts::CrossContextDelegate>);
            virtual(1) fn Finalize();
            static fn FreeNamedDataSlot(name: __il::Gc<__il::Il2CppString>);
            virtual(8) fn Freeze();
            inst fn GetClientContextSinkChain() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
            static fn GetData(slot: __il::Gc<crate::System::LocalDataStoreSlot>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetDynamicPropertyCollection(obj: __il::Gc<crate::System::ContextBoundObject>, ctx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>) -> __il::Gc<crate::System::Runtime::Remoting::Contexts::DynamicPropertyCollection>;
            static fn GetNamedDataSlot(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::LocalDataStoreSlot>;
            virtual(6) fn GetProperty(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::Remoting::Contexts::IContextProperty>;
            inst fn GetServerContextSinkChain() -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
            ctor fn New();
            inst fn NotifyDynamicSinks(start: bool, req_msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, client_site: bool, _cordl_async: bool);
            static fn NotifyGlobalDynamicSinks(start: bool, req_msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, client_site: bool, _cordl_async: bool);
            static fn RegisterContext(ctx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>);
            static fn RegisterDynamicProperty(prop: __il::Gc<crate::System::Runtime::Remoting::Contexts::IDynamicProperty>, obj: __il::Gc<crate::System::ContextBoundObject>, ctx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>) -> bool;
            static fn ReleaseContext(ctx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>);
            static fn SetData(slot: __il::Gc<crate::System::LocalDataStoreSlot>, data: __il::Gc<__il::Il2CppObject>);
            virtual(7) fn SetProperty(prop: __il::Gc<crate::System::Runtime::Remoting::Contexts::IContextProperty>);
            static fn SwitchToContext(newContext: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>) -> __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn UnregisterDynamicProperty(name: __il::Gc<__il::Il2CppString>, obj: __il::Gc<crate::System::ContextBoundObject>, ctx: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>) -> bool;
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_ContextID() -> i32;
            virtual(5) fn get_ContextProperties() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Runtime::Remoting::Contexts::IContextProperty>>>;
            static fn get_DefaultContext() -> __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>;
            inst fn get_HasDynamicSinks() -> bool;
            inst fn get_HasExitSinks() -> bool;
            static fn get_HasGlobalDynamicSinks() -> bool;
            inst fn get_IsDefaultContext() -> bool;
            inst fn get_MyLocalStore() -> __il::Gc<crate::System::LocalDataStore>;
            inst fn get_NeedsContextSink() -> bool;
        }
    }
}
