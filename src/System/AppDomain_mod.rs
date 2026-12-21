use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+AppDomain")]
cordl_type! {
    #[il2cpp("System", "AppDomain", feature = "System+AppDomain")]
    class AppDomain: crate::System::MarshalByRefObject {
        fields {
            pub _mono_app_domain: crate::System::IntPtr,
            pub _evidence: __il::Gc<__il::Il2CppObject>,
            pub _granted: __il::Gc<__il::Il2CppObject>,
            pub _principalPolicy: i32,
            pub AssemblyLoad: __il::Gc<crate::System::AssemblyLoadEventHandler>,
            pub AssemblyResolve: __il::Gc<crate::System::ResolveEventHandler>,
            pub DomainUnload: __il::Gc<crate::System::EventHandler>,
            pub ProcessExit: __il::Gc<crate::System::EventHandler>,
            pub ResourceResolve: __il::Gc<crate::System::ResolveEventHandler>,
            pub TypeResolve: __il::Gc<crate::System::ResolveEventHandler>,
            pub UnhandledException: __il::Gc<crate::System::UnhandledExceptionEventHandler>,
            pub FirstChanceException: __il::Gc<crate::System::EventHandler_1<__il::Gc<crate::System::Runtime::ExceptionServices::FirstChanceExceptionEventArgs>>>,
            pub _domain_manager: __il::Gc<__il::Il2CppObject>,
            pub ReflectionOnlyAssemblyResolve: __il::Gc<crate::System::ResolveEventHandler>,
            pub _activation: __il::Gc<__il::Il2CppObject>,
            pub _applicationIdentity: __il::Gc<__il::Il2CppObject>,
            pub compatibility_switch: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn DoAssemblyLoad(assembly: __il::Gc<crate::System::Reflection::Assembly>);
            inst fn DoAssemblyResolve(name: __il::Gc<__il::Il2CppString>, requestingAssembly: __il::Gc<crate::System::Reflection::Assembly>, refonly: bool) -> __il::Gc<crate::System::Reflection::Assembly>;
            inst fn DoDomainUnload();
            inst fn DoResourceResolve(name: __il::Gc<__il::Il2CppString>, requesting: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<crate::System::Reflection::Assembly>;
            inst fn DoTypeResolve(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::Assembly>;
            inst fn GetAssemblies_1() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::Assembly>>> = "GetAssemblies";
            inst fn GetAssemblies__cordl_bool0(refOnly: bool) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::Assembly>>> = "GetAssemblies";
            inst fn GetData(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetMarshalledDomainObjRef() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetProcessGuid() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn InitializeLifetimeService() -> __il::Gc<__il::Il2CppObject>;
            static fn InternalGetContext() -> __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>;
            static fn InternalGetDefaultContext() -> __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>;
            static fn InternalGetProcessGuid(newguid: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn InternalIsFinalizingForUnload(domain_id: i32) -> bool;
            static fn InternalPopDomainRef();
            static fn InternalPushDomainRefByID(domain_id: i32);
            static fn InternalSetContext(context: __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>) -> __il::Gc<crate::System::Runtime::Remoting::Contexts::Context>;
            static fn InternalSetDomain(context: __il::Gc<crate::System::AppDomain>) -> __il::Gc<crate::System::AppDomain>;
            static fn InternalSetDomainByID(domain_id: i32) -> __il::Gc<crate::System::AppDomain>;
            static fn InvokeInDomainByID(domain_id: i32, method: __il::Gc<crate::System::Reflection::MethodInfo>, obj: __il::Gc<__il::Il2CppObject>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn IsAppXModel() -> bool;
            inst fn IsFinalizingForUnload() -> bool;
            inst fn LoadAssembly(assemblyRef: __il::Gc<__il::Il2CppString>, securityEvidence: __il::Gc<crate::System::Security::Policy::Evidence>, refOnly: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Reflection::Assembly>;
            inst fn LoadSatellite(assemblyRef: __il::Gc<crate::System::Reflection::AssemblyName>, throwOnError: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Reflection::Assembly>;
            inst fn Load_Evidence__cordl_bool_ByRefMut1(assemblyString: __il::Gc<__il::Il2CppString>, assemblySecurity: __il::Gc<crate::System::Security::Policy::Evidence>, refonly: bool, stackMark: __il::ByRefMut<crate::System::Threading::StackCrawlMark>) -> __il::Gc<crate::System::Reflection::Assembly> = "Load";
            inst fn Load_Il2CppString0(assemblyString: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Reflection::Assembly> = "Load";
            ctor fn New();
            inst fn ProcessMessageInDomain(arrRequest: __il::Gc<__il::Il2CppArray<u8>>, cadMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::CADMethodCallMessage>, arrResponse: __il::ByRefMut<__il::Gc<__il::Il2CppArray<u8>>>, cadMrm: __il::ByRefMut<__il::Gc<crate::System::Runtime::Remoting::Messaging::CADMethodReturnMessage>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            inst fn add_DomainUnload(value: __il::Gc<crate::System::EventHandler>);
            inst fn add_ProcessExit(value: __il::Gc<crate::System::EventHandler>);
            inst fn add_UnhandledException(value: __il::Gc<crate::System::UnhandledExceptionEventHandler>);
            static fn getCurDomain() -> __il::Gc<crate::System::AppDomain>;
            inst fn getDomainID() -> i32;
            inst fn getFriendlyName() -> __il::Gc<__il::Il2CppString>;
            static fn get_CurrentDomain() -> __il::Gc<crate::System::AppDomain>;
            inst fn get_FriendlyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsFullyTrusted() -> bool;
            inst fn get_IsHomogenous() -> bool;
            inst fn remove_DomainUnload(value: __il::Gc<crate::System::EventHandler>);
            inst fn remove_ProcessExit(value: __il::Gc<crate::System::EventHandler>);
            inst fn remove_UnhandledException(value: __il::Gc<crate::System::UnhandledExceptionEventHandler>);
        }
    }
}
